use super::canonical_uid;
use crate::integrations::upnp;
use anyhow::{Context, Result};
use quick_xml::{Reader, events::Event};
use std::collections::HashSet;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SonosTopology {
    pub groups: Vec<SonosGroup>,
}

impl SonosTopology {
    pub fn group_for(&self, uid: &str) -> Option<&SonosGroup> {
        let uid = canonical_uid(uid)?;
        self.groups
            .iter()
            .find(|group| group.members.iter().any(|member| member.uid == uid))
    }

    pub fn coordinator_for(&self, uid: &str) -> Option<&str> {
        self.group_for(uid).map(|group| group.coordinator.as_str())
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SonosGroup {
    pub id: String,
    pub coordinator: String,
    pub members: Vec<SonosMember>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SonosMember {
    pub uid: String,
    pub name: String,
    pub model_name: Option<String>,
    pub software_version: Option<String>,
    pub invisible: bool,
    pub satellites: Vec<String>,
}

pub async fn topology(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
) -> Result<SonosTopology> {
    let service = device
        .service("ZoneGroupTopology")
        .ok_or_else(|| anyhow::anyhow!("Sonos player has no ZoneGroupTopology service"))?;
    let values = upnp::soap_action(client, service, "GetZoneGroupState", &[]).await?;
    parse(
        values
            .get("ZoneGroupState")
            .map(String::as_str)
            .unwrap_or_default(),
    )
}

fn parse(xml: &str) -> Result<SonosTopology> {
    anyhow::ensure!(xml.len() <= 1024 * 1024, "Sonos topology is too large");
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);
    let mut groups = Vec::new();
    let mut group = None::<SonosGroup>;
    let mut member = None::<SonosMember>;
    let mut depth = 0_u8;
    loop {
        match reader.read_event().context("invalid Sonos topology XML")? {
            Event::Start(start) => {
                depth = depth.saturating_add(1);
                anyhow::ensure!(depth <= 24, "Sonos topology nesting is too deep");
                match start.local_name().as_ref() {
                    b"ZoneGroup" => {
                        anyhow::ensure!(group.is_none(), "nested Sonos groups are invalid");
                        group = Some(start_group(&reader, &start)?);
                    }
                    b"ZoneGroupMember" if group.is_some() => {
                        anyhow::ensure!(member.is_none(), "nested Sonos members are invalid");
                        member = Some(start_member(&reader, &start)?)
                    }
                    b"Satellite" => {
                        if let Some(member) = member.as_mut() {
                            add_satellite(&reader, &start, member)?;
                        }
                    }
                    _ => {}
                }
            }
            Event::Empty(start) => match start.local_name().as_ref() {
                b"ZoneGroupMember" => {
                    if let Some(group) = group.as_mut() {
                        group.members.push(start_member(&reader, &start)?);
                    }
                }
                b"Satellite" => {
                    if let Some(member) = member.as_mut() {
                        add_satellite(&reader, &start, member)?;
                    }
                }
                _ => {}
            },
            Event::End(end) => {
                match end.local_name().as_ref() {
                    b"ZoneGroupMember" => {
                        if let (Some(group), Some(member)) = (group.as_mut(), member.take()) {
                            group.members.push(member);
                        }
                    }
                    b"ZoneGroup" => {
                        if let Some(group) = group.take() {
                            groups.push(group);
                        }
                    }
                    _ => {}
                }
                depth = depth.saturating_sub(1);
            }
            Event::DocType(_) => anyhow::bail!("Sonos topology cannot contain a document type"),
            Event::Eof => break,
            _ => {}
        }
    }
    validate(&groups)?;
    Ok(SonosTopology { groups })
}

fn validate(groups: &[SonosGroup]) -> Result<()> {
    anyhow::ensure!(groups.len() <= 64, "Sonos topology has too many groups");
    let mut group_ids = HashSet::new();
    let mut member_ids = HashSet::new();
    for group in groups {
        anyhow::ensure!(group_ids.insert(&group.id), "duplicate Sonos group");
        anyhow::ensure!(
            group
                .members
                .iter()
                .any(|member| member.uid == group.coordinator),
            "Sonos group coordinator is not a member"
        );
        for member in &group.members {
            anyhow::ensure!(member_ids.insert(&member.uid), "duplicate Sonos player");
        }
    }
    Ok(())
}

fn start_group(
    reader: &Reader<&[u8]>,
    start: &quick_xml::events::BytesStart<'_>,
) -> Result<SonosGroup> {
    Ok(SonosGroup {
        id: bounded_attribute(reader, start, b"ID", 256)?.context("Sonos group has no ID")?,
        coordinator: canonical_uid(
            &bounded_attribute(reader, start, b"Coordinator", 128)?
                .context("Sonos group has no coordinator")?,
        )
        .context("Sonos group has an invalid coordinator")?,
        members: Vec::new(),
    })
}

fn start_member(
    reader: &Reader<&[u8]>,
    start: &quick_xml::events::BytesStart<'_>,
) -> Result<SonosMember> {
    let uid = canonical_uid(
        &bounded_attribute(reader, start, b"UUID", 128)?
            .context("Sonos group member has no UUID")?,
    )
    .context("Sonos group member has an invalid UUID")?;
    Ok(SonosMember {
        uid,
        name: bounded_attribute(reader, start, b"ZoneName", 256)?
            .filter(|name| !name.trim().is_empty())
            .unwrap_or_else(|| "Sonos player".into()),
        model_name: bounded_attribute(reader, start, b"ModelName", 256)?,
        software_version: bounded_attribute(reader, start, b"SoftwareVersion", 256)?,
        invisible: bounded_attribute(reader, start, b"Invisible", 8)?
            .is_some_and(|value| matches!(value.as_str(), "1" | "true" | "TRUE")),
        satellites: Vec::new(),
    })
}

fn add_satellite(
    reader: &Reader<&[u8]>,
    start: &quick_xml::events::BytesStart<'_>,
    member: &mut SonosMember,
) -> Result<()> {
    if let Some(uid) =
        bounded_attribute(reader, start, b"UUID", 128)?.and_then(|uid| canonical_uid(&uid))
        && !member.satellites.contains(&uid)
        && member.satellites.len() < 16
    {
        member.satellites.push(uid);
    }
    Ok(())
}

fn bounded_attribute(
    reader: &Reader<&[u8]>,
    start: &quick_xml::events::BytesStart<'_>,
    name: &[u8],
    maximum: usize,
) -> Result<Option<String>> {
    let value = start
        .attributes()
        .with_checks(false)
        .find_map(|attribute| match attribute {
            Ok(attribute) if attribute.key.local_name().as_ref() == name => Some(
                attribute
                    .decode_and_unescape_value(reader.decoder())
                    .map(|value| value.into_owned())
                    .context("invalid Sonos topology attribute value"),
            ),
            Ok(_) => None,
            Err(error) => Some(Err(
                anyhow::Error::new(error).context("invalid Sonos topology attribute")
            )),
        })
        .transpose()?;
    anyhow::ensure!(
        value.as_ref().is_none_or(|value| value.len() <= maximum),
        "Sonos topology attribute is too long"
    );
    Ok(value)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_groups_members_and_bonded_satellites() {
        let topology = parse(
            r#"<ZoneGroups><ZoneGroup Coordinator="RINCON_A01400" ID="RINCON_A01400:1"><ZoneGroupMember UUID="RINCON_A01400" ZoneName="Lounge" ModelName="Arc" SoftwareVersion="82.1" Invisible="0"><Satellite UUID="RINCON_SUB01400"/></ZoneGroupMember><ZoneGroupMember UUID="rincon_b01400" ZoneName="Kitchen" ModelName="Era 100" Invisible="0"/></ZoneGroup></ZoneGroups>"#,
        )
        .expect("topology");
        assert_eq!(topology.groups.len(), 1);
        assert_eq!(topology.groups[0].members[0].name, "Lounge");
        assert_eq!(
            topology.groups[0].members[0].satellites,
            vec!["RINCON_SUB01400"]
        );
        assert_eq!(
            topology.coordinator_for("uuid:rincon_b01400"),
            Some("RINCON_A01400")
        );
    }

    #[test]
    fn rejects_spoofed_or_inconsistent_topology() {
        assert!(parse("<!DOCTYPE foo><ZoneGroups/>").is_err());
        assert!(
            parse(r#"<ZoneGroups><ZoneGroup Coordinator="RINCON_MISSING" ID="group"><ZoneGroupMember UUID="RINCON_A" ZoneName="A"/></ZoneGroup></ZoneGroups>"#)
                .is_err()
        );
    }
}
