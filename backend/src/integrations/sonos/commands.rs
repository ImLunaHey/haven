use super::command_authoring::action_spec;
use crate::integrations::upnp;
use anyhow::{Context, Result};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SonosPlayMode {
    Normal,
    RepeatAll,
    RepeatOne,
    Shuffle,
    ShuffleNoRepeat,
    ShuffleRepeatOne,
}

impl SonosPlayMode {
    pub(super) fn wire(self) -> &'static str {
        match self {
            Self::Normal => "NORMAL",
            Self::RepeatAll => "REPEAT_ALL",
            Self::RepeatOne => "REPEAT_ONE",
            Self::Shuffle => "SHUFFLE",
            Self::ShuffleNoRepeat => "SHUFFLE_NOREPEAT",
            Self::ShuffleRepeatOne => "SHUFFLE_REPEAT_ONE",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        match value.trim().to_ascii_lowercase().as_str() {
            "normal" => Some(Self::Normal),
            "repeat_all" => Some(Self::RepeatAll),
            "repeat_one" => Some(Self::RepeatOne),
            "shuffle" => Some(Self::Shuffle),
            "shuffle_norepeat" => Some(Self::ShuffleNoRepeat),
            "shuffle_repeat_one" => Some(Self::ShuffleRepeatOne),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SonosCommand {
    Play,
    Pause,
    Stop,
    Next,
    Previous,
    Seek {
        position_seconds: u64,
    },
    SeekTrack {
        index: u32,
    },
    SetVolume {
        volume: u8,
    },
    SetMute {
        muted: bool,
    },
    SetCrossfade {
        enabled: bool,
    },
    SetBass {
        level: i8,
    },
    SetTreble {
        level: i8,
    },
    SetLoudness {
        enabled: bool,
    },
    SetNightSound {
        enabled: bool,
    },
    SetSpeechEnhancement {
        enabled: bool,
    },
    SetPlayMode {
        mode: SonosPlayMode,
    },
    SetUri {
        uri: String,
        metadata: String,
    },
    AddUriToQueue {
        uri: String,
        metadata: String,
        position: u32,
        as_next: bool,
    },
    RemoveQueueItem {
        index: u32,
    },
    Join {
        coordinator_uid: String,
    },
    Unjoin,
    ClearQueue,
}

pub async fn execute(
    client: &reqwest::Client,
    device: &upnp::UpnpDevice,
    command: &SonosCommand,
) -> Result<()> {
    let spec = action_spec(command)?;
    let service = device
        .service(spec.service)
        .with_context(|| format!("Sonos player has no {} service", spec.service))?;
    let arguments = spec
        .arguments
        .iter()
        .map(|(name, value)| (name.as_str(), value.as_str()))
        .collect::<Vec<_>>();
    upnp::soap_action(client, service, spec.action, &arguments).await?;
    Ok(())
}

pub fn queue_url(uri: &str, title: &str, position: u32, as_next: bool) -> Result<SonosCommand> {
    anyhow::ensure!(
        title.trim().len() <= 512 && !title.trim().is_empty(),
        "Sonos queue title is invalid"
    );
    anyhow::ensure!(
        reqwest::Url::parse(uri).is_ok_and(|url| matches!(url.scheme(), "http" | "https")),
        "Sonos queue source must be HTTP(S)"
    );
    let title = quick_xml::escape::escape(title.trim());
    let uri_xml = quick_xml::escape::escape(uri);
    let metadata = format!(
        "<DIDL-Lite xmlns=\"urn:schemas-upnp-org:metadata-1-0/DIDL-Lite/\" xmlns:dc=\"http://purl.org/dc/elements/1.1/\" xmlns:upnp=\"urn:schemas-upnp-org:metadata-1-0/upnp/\"><item id=\"\" parentID=\"\" restricted=\"1\"><dc:title>{title}</dc:title><upnp:class>object.item.audioItem</upnp:class><res protocolInfo=\"http-get:*:audio/*:*\">{uri_xml}</res></item></DIDL-Lite>"
    );
    Ok(SonosCommand::AddUriToQueue {
        uri: uri.into(),
        metadata,
        position,
        as_next,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn authors_escaped_http_queue_items() {
        let command =
            queue_url("https://example.test/a?b=1&c=2", "A & B", 0, false).expect("queue item");
        let SonosCommand::AddUriToQueue { metadata, .. } = command else {
            panic!("wrong command")
        };
        assert!(metadata.contains("A &amp; B"));
        assert!(metadata.contains("b=1&amp;c=2"));
        assert!(queue_url("file:///secret", "Secret", 0, false).is_err());
    }
}
