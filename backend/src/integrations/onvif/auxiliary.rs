use super::{ServiceClient, xml};
use anyhow::Result;
use quick_xml::escape::escape;
use reqwest::Url;
use std::collections::HashSet;

const PTZ_NAMESPACE: &str = "http://www.onvif.org/ver20/ptz/wsdl";

pub async fn commands(client: &ServiceClient, endpoint: &Url) -> Result<Vec<String>> {
    let response = client
        .action(
            endpoint,
            &format!("{PTZ_NAMESPACE}/GetNodes"),
            &format!("<tptz:GetNodes xmlns:tptz=\"{PTZ_NAMESPACE}\" />"),
        )
        .await?;
    parse_commands(&response)
}

pub async fn send(
    client: &ServiceClient,
    endpoint: &Url,
    profile_token: &str,
    command: &str,
) -> Result<()> {
    validate_token(profile_token)?;
    validate_command(command)?;
    let token = escape(profile_token);
    let command = escape(command);
    let body = format!(
        "<tptz:SendAuxiliaryCommand xmlns:tptz=\"{PTZ_NAMESPACE}\"><tptz:ProfileToken>{token}</tptz:ProfileToken><tptz:AuxiliaryData>{command}</tptz:AuxiliaryData></tptz:SendAuxiliaryCommand>"
    );
    client
        .action(
            endpoint,
            &format!("{PTZ_NAMESPACE}/SendAuxiliaryCommand"),
            &body,
        )
        .await?;
    Ok(())
}

fn parse_commands(payload: &str) -> Result<Vec<String>> {
    let values = xml::elements(payload, 2 * 1024 * 1024)?;
    let mut seen = HashSet::new();
    Ok(values
        .iter()
        .filter(|value| {
            value
                .path
                .last()
                .is_some_and(|name| name == "AuxiliaryCommands")
        })
        .map(|value| value.text.trim())
        .filter(|command| validate_command(command).is_ok())
        .filter(|command| seen.insert(command.to_ascii_lowercase()))
        .take(64)
        .map(str::to_owned)
        .collect())
}

fn validate_token(token: &str) -> Result<()> {
    anyhow::ensure!(
        !token.trim().is_empty() && token.len() <= 256 && !token.contains(['\0', '\r', '\n']),
        "invalid ONVIF profile token"
    );
    Ok(())
}

fn validate_command(value: &str) -> Result<()> {
    anyhow::ensure!(
        !value.trim().is_empty()
            && value.len() <= 256
            && value
                .bytes()
                .all(|byte| byte.is_ascii_graphic() && !matches!(byte, b'<' | b'>' | b'&')),
        "invalid ONVIF PTZ auxiliary value"
    );
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn discovers_bounded_unique_commands() {
        let commands = parse_commands(r#"<Envelope><Body><GetNodesResponse><PTZNode><AuxiliaryCommands>tt:Wiper|On</AuxiliaryCommands><AuxiliaryCommands>tt:Wiper|Off</AuxiliaryCommands><AuxiliaryCommands>tt:Wiper|On</AuxiliaryCommands><AuxiliaryCommands>bad&lt;command</AuxiliaryCommands></PTZNode></GetNodesResponse></Body></Envelope>"#).expect("commands");
        assert_eq!(commands, ["tt:Wiper|On", "tt:Wiper|Off"]);
    }

    #[test]
    fn rejects_values_that_could_escape_the_soap_boundary() {
        assert!(validate_command("tt:Wiper|On").is_ok());
        assert!(validate_command("tt:Wiper&On").is_err());
        assert!(validate_command("").is_err());
        assert!(validate_token("profile<&").is_ok());
    }
}
