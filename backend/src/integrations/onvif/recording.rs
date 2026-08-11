use super::{ServiceClient, recording_parser::parse_recordings, xml};
use anyhow::{Context, Result};
use chrono::{DateTime, Utc};
use reqwest::Url;
use sha2::{Digest, Sha256};

const RECORDING_NAMESPACE: &str = "http://www.onvif.org/ver10/recording/wsdl";
const SEARCH_NAMESPACE: &str = "http://www.onvif.org/ver10/search/wsdl";
const MAX_RECORDINGS: usize = 64;
const MAX_SEARCH_PAGES: usize = 4;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingStatus {
    Initiated,
    Recording,
    Stopped,
    Removing,
    Removed,
    Unknown,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecordingTrackType {
    Video,
    Audio,
    Metadata,
    Extended,
    Unknown,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordingTrack {
    pub token: String,
    pub kind: Option<RecordingTrackType>,
    pub description: Option<String>,
    pub data_from: Option<DateTime<Utc>>,
    pub data_to: Option<DateTime<Utc>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Recording {
    pub token: String,
    pub name: Option<String>,
    pub location: Option<String>,
    pub description: Option<String>,
    pub content: Option<String>,
    pub maximum_retention_time: Option<String>,
    pub earliest_recording: Option<DateTime<Utc>>,
    pub latest_recording: Option<DateTime<Utc>>,
    pub status: Option<RecordingStatus>,
    pub tracks: Vec<RecordingTrack>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RecordingInventory {
    pub recordings: Vec<Recording>,
    pub search_complete: bool,
}

pub fn id(token: &str) -> String {
    let digest = hex::encode(Sha256::digest(token.as_bytes()));
    digest[..24].to_owned()
}

pub async fn inventory(
    client: &ServiceClient,
    recording_endpoint: Option<&Url>,
    search_endpoint: Option<&Url>,
) -> RecordingInventory {
    let direct = async {
        match recording_endpoint {
            Some(endpoint) => recordings(client, endpoint).await.unwrap_or_default(),
            None => Vec::new(),
        }
    };
    let searched = async {
        match search_endpoint {
            Some(endpoint) => search_recordings(client, endpoint)
                .await
                .unwrap_or_default(),
            None => RecordingInventory::default(),
        }
    };
    let (mut direct, searched) = tokio::join!(direct, searched);
    merge_recordings(&mut direct, searched.recordings);
    direct.sort_by(|left, right| recording_name(left).cmp(recording_name(right)));
    RecordingInventory {
        recordings: direct,
        search_complete: search_endpoint.is_none() || searched.search_complete,
    }
}

async fn recordings(client: &ServiceClient, endpoint: &Url) -> Result<Vec<Recording>> {
    let response = client
        .action(
            endpoint,
            &format!("{RECORDING_NAMESPACE}/GetRecordings"),
            &format!("<trc:GetRecordings xmlns:trc=\"{RECORDING_NAMESPACE}\" />"),
        )
        .await?;
    parse_recordings(&response, "RecordingItem")
}

async fn search_recordings(client: &ServiceClient, endpoint: &Url) -> Result<RecordingInventory> {
    let token = begin_search(client, endpoint).await?;
    let result = collect_search_results(client, endpoint, &token).await;
    let end_result = end_search(client, endpoint, &token).await;
    match (result, end_result) {
        (Ok(inventory), Ok(())) => Ok(inventory),
        (Err(error), _) => Err(error),
        (Ok(_), Err(error)) => Err(error).context("failed to close ONVIF recording search"),
    }
}

async fn begin_search(client: &ServiceClient, endpoint: &Url) -> Result<String> {
    let response = client
        .action(
            endpoint,
            &format!("{SEARCH_NAMESPACE}/FindRecordings"),
            &format!("<tse:FindRecordings xmlns:tse=\"{SEARCH_NAMESPACE}\"><tse:Scope/><tse:MaxMatches>{MAX_RECORDINGS}</tse:MaxMatches><tse:KeepAliveTime>PT10S</tse:KeepAliveTime></tse:FindRecordings>"),
        )
        .await?;
    let values = xml::elements(&response, 2 * 1024 * 1024)?;
    let token = xml::first_text(&values, "SearchToken").context("search returned no token")?;
    bounded_token(token).context("search returned an invalid token")
}

async fn collect_search_results(
    client: &ServiceClient,
    endpoint: &Url,
    token: &str,
) -> Result<RecordingInventory> {
    let mut recordings = Vec::new();
    for _ in 0..MAX_SEARCH_PAGES {
        let page = search_page(client, endpoint, token).await?;
        merge_recordings(&mut recordings, page.recordings);
        if page.search_complete || recordings.len() >= MAX_RECORDINGS {
            return Ok(RecordingInventory {
                recordings,
                search_complete: page.search_complete,
            });
        }
    }
    Ok(RecordingInventory {
        recordings,
        search_complete: false,
    })
}

async fn search_page(
    client: &ServiceClient,
    endpoint: &Url,
    token: &str,
) -> Result<RecordingInventory> {
    let token = quick_xml::escape::escape(token);
    let response = client
        .action(
            endpoint,
            &format!("{SEARCH_NAMESPACE}/GetRecordingSearchResults"),
            &format!("<tse:GetRecordingSearchResults xmlns:tse=\"{SEARCH_NAMESPACE}\"><tse:SearchToken>{token}</tse:SearchToken><tse:MinResults>0</tse:MinResults><tse:MaxResults>{MAX_RECORDINGS}</tse:MaxResults><tse:WaitTime>PT2S</tse:WaitTime></tse:GetRecordingSearchResults>"),
        )
        .await?;
    let values = xml::elements(&response, 2 * 1024 * 1024)?;
    let search_complete = xml::first_text(&values, "SearchState")
        .is_some_and(|state| state.eq_ignore_ascii_case("Completed"));
    Ok(RecordingInventory {
        recordings: parse_recordings(&response, "RecordingInformation")?,
        search_complete,
    })
}

async fn end_search(client: &ServiceClient, endpoint: &Url, token: &str) -> Result<()> {
    let token = quick_xml::escape::escape(token);
    client
        .action(
            endpoint,
            &format!("{SEARCH_NAMESPACE}/EndSearch"),
            &format!("<tse:EndSearch xmlns:tse=\"{SEARCH_NAMESPACE}\"><tse:SearchToken>{token}</tse:SearchToken></tse:EndSearch>"),
        )
        .await?;
    Ok(())
}

fn merge_recordings(target: &mut Vec<Recording>, incoming: Vec<Recording>) {
    for recording in incoming.into_iter().take(MAX_RECORDINGS) {
        if let Some(current) = target.iter_mut().find(|item| item.token == recording.token) {
            merge_recording(current, recording);
        } else if target.len() < MAX_RECORDINGS {
            target.push(recording);
        }
    }
}

fn merge_recording(current: &mut Recording, richer: Recording) {
    current.name = richer.name.or(current.name.take());
    current.location = richer.location.or(current.location.take());
    current.description = richer.description.or(current.description.take());
    current.content = richer.content.or(current.content.take());
    current.maximum_retention_time = richer
        .maximum_retention_time
        .or(current.maximum_retention_time.take());
    current.earliest_recording = richer.earliest_recording.or(current.earliest_recording);
    current.latest_recording = richer.latest_recording.or(current.latest_recording);
    current.status = richer.status.or(current.status);
    if !richer.tracks.is_empty() {
        current.tracks = richer.tracks;
    }
}

fn bounded_token(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= 256 && !value.contains(['\0', '\r', '\n']))
        .then(|| value.to_owned())
}

fn recording_name(recording: &Recording) -> &str {
    recording
        .name
        .as_deref()
        .or(recording.content.as_deref())
        .unwrap_or(&recording.token)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};

    #[test]
    fn public_recording_ids_are_stable_and_do_not_expose_protocol_tokens() {
        let handle = id("vendor-recording-token");
        assert_eq!(handle.len(), 24);
        assert_eq!(handle, id("vendor-recording-token"));
        assert!(!handle.contains("vendor"));
    }

    #[tokio::test]
    async fn search_is_bounded_and_always_ends_its_session() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            for expected in ["FindRecordings", "GetRecordingSearchResults", "EndSearch"] {
                let (mut stream, _) = listener.accept().await.expect("accept");
                let request = read_request(&mut stream).await;
                assert!(request.contains(expected));
                assert!(!request.contains("<tse:MaxMatches>65</tse:MaxMatches>"));
                let body = match expected {
                    "FindRecordings" => {
                        "<FindRecordingsResponse><SearchToken>safe-token</SearchToken></FindRecordingsResponse>"
                    }
                    "GetRecordingSearchResults" => {
                        "<GetRecordingSearchResultsResponse><ResultList><SearchState>Completed</SearchState><RecordingInformation><RecordingToken>front</RecordingToken><Source><Name>Front</Name></Source><Content>Archive</Content><RecordingStatus>Stopped</RecordingStatus></RecordingInformation></ResultList></GetRecordingSearchResultsResponse>"
                    }
                    _ => "<EndSearchResponse />",
                };
                let response = format!(
                    "HTTP/1.1 200 OK\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream
                    .write_all(response.as_bytes())
                    .await
                    .expect("response");
            }
        });
        let endpoint = Url::parse(&format!("http://{address}/search")).expect("endpoint");
        let client = ServiceClient::new(&endpoint, None, true, 2).expect("client");
        let inventory = search_recordings(&client, &endpoint)
            .await
            .expect("inventory");
        assert!(inventory.search_complete);
        assert_eq!(inventory.recordings[0].token, "front");
        server.await.expect("server");
    }

    #[tokio::test]
    async fn search_closes_its_session_when_result_collection_fails() {
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0")
            .await
            .expect("listener");
        let address = listener.local_addr().expect("address");
        let server = tokio::spawn(async move {
            for (expected, status, body) in [
                (
                    "FindRecordings",
                    "200 OK",
                    "<FindRecordingsResponse><SearchToken>safe-token</SearchToken></FindRecordingsResponse>",
                ),
                ("GetRecordingSearchResults", "500 Internal Server Error", ""),
                ("EndSearch", "200 OK", "<EndSearchResponse />"),
            ] {
                let (mut stream, _) = listener.accept().await.expect("accept");
                assert!(read_request(&mut stream).await.contains(expected));
                let response = format!(
                    "HTTP/1.1 {status}\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{body}",
                    body.len()
                );
                stream
                    .write_all(response.as_bytes())
                    .await
                    .expect("response");
            }
        });
        let endpoint = Url::parse(&format!("http://{address}/search")).expect("endpoint");
        let client = ServiceClient::new(&endpoint, None, true, 2).expect("client");
        assert!(search_recordings(&client, &endpoint).await.is_err());
        server.await.expect("server proves EndSearch was sent");
    }

    async fn read_request(stream: &mut tokio::net::TcpStream) -> String {
        let mut request = Vec::new();
        let mut buffer = [0_u8; 4096];
        loop {
            let length = stream.read(&mut buffer).await.expect("read");
            if length == 0 {
                break;
            }
            request.extend_from_slice(&buffer[..length]);
            if request.windows(13).any(|value| value == b"</s:Envelope>") {
                break;
            }
        }
        String::from_utf8(request).expect("UTF-8 request")
    }
}
