use super::{dialect, supported_language, valid_tld};
use anyhow::{Context, Result, ensure};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures::StreamExt;
use reqwest::header::{CONTENT_TYPE, REFERER, USER_AGENT};

const MAX_TEXT_CHARS: usize = 1_000;
const MAX_PART_CHARS: usize = 100;
const MAX_RESPONSE_BYTES: usize = 2 * 1024 * 1024;
const RPC: &str = "jQ1olc";

pub(crate) async fn synthesize(
    client: &reqwest::Client,
    text: &str,
    language: &str,
    tld: &str,
    slow: bool,
) -> Result<Vec<u8>> {
    let text = text.split_whitespace().collect::<Vec<_>>().join(" ");
    let count = text.chars().count();
    ensure!(
        (1..=MAX_TEXT_CHARS).contains(&count),
        "speech text must contain 1 to {MAX_TEXT_CHARS} characters"
    );
    ensure!(supported_language(language), "unsupported speech language");
    ensure!(valid_tld(tld), "invalid Google Translate country domain");
    let (language, tld) = dialect(language, tld);
    let endpoint =
        format!("https://translate.google.{tld}/_/TranslateWebserverUi/data/batchexecute");
    let mut audio = Vec::new();
    for part in text_parts(&text) {
        let parameter = serde_json::json!([part, language, slow.then_some(true), "null"]);
        let request = serde_json::json!([[[RPC, parameter.to_string(), null, "generic"]]]);
        let response = client
            .post(&endpoint)
            .header(REFERER, format!("https://translate.google.{tld}/"))
            .header(USER_AGENT, "Mozilla/5.0 Haven/0.1 GoogleTranslateTTS")
            .header(
                CONTENT_TYPE,
                "application/x-www-form-urlencoded;charset=utf-8",
            )
            .form(&[("f.req", request.to_string())])
            .send()
            .await
            .context("Google Translate speech request failed")?
            .error_for_status()
            .context("Google Translate rejected the speech request")?;
        let body = bounded_body(response).await?;
        audio.extend(decode_audio(&body)?);
        ensure!(
            audio.len() <= 8 * 1024 * 1024,
            "generated speech exceeded the audio limit"
        );
    }
    ensure!(
        !audio.is_empty(),
        "Google Translate returned empty speech audio"
    );
    Ok(audio)
}

async fn bounded_body(response: reqwest::Response) -> Result<Vec<u8>> {
    let mut stream = response.bytes_stream();
    let mut body = Vec::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.context("could not read Google Translate response")?;
        ensure!(
            body.len() + chunk.len() <= MAX_RESPONSE_BYTES,
            "Google Translate response exceeded the limit"
        );
        body.extend_from_slice(&chunk);
    }
    Ok(body)
}

fn decode_audio(body: &[u8]) -> Result<Vec<u8>> {
    let body = std::str::from_utf8(body).context("Google Translate response was not UTF-8")?;
    for line in body.lines().filter(|line| line.starts_with("[[")) {
        let outer: serde_json::Value =
            serde_json::from_str(line).context("Google Translate response envelope was invalid")?;
        let Some(payload) = outer.pointer("/0/2").and_then(serde_json::Value::as_str) else {
            continue;
        };
        let encoded: Vec<String> =
            serde_json::from_str(payload).context("Google Translate audio payload was invalid")?;
        let Some(encoded) = encoded.first() else {
            continue;
        };
        return STANDARD
            .decode(encoded)
            .context("Google Translate audio was not valid base64");
    }
    anyhow::bail!("Google Translate response did not contain speech audio")
}

fn text_parts(text: &str) -> Vec<String> {
    let characters = text.chars().collect::<Vec<_>>();
    let mut start = 0;
    let mut parts = Vec::new();
    while start < characters.len() {
        let limit = (start + MAX_PART_CHARS).min(characters.len());
        let end = if limit == characters.len() {
            limit
        } else {
            (start + 40..limit)
                .rev()
                .find(|index| {
                    characters[*index].is_whitespace() || ".,;:!?".contains(characters[*index])
                })
                .map_or(limit, |index| index + 1)
        };
        let part = characters[start..end].iter().collect::<String>();
        let trimmed = part.trim();
        if !trimmed.is_empty() {
            parts.push(trimmed.to_owned());
        }
        start = end;
    }
    parts
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_split_at_human_boundaries_without_losing_words() {
        let text = "A calm home should explain what it is doing without filling every room with noisy status messages. This second sentence keeps the sample beyond one request.";
        let parts = text_parts(text);
        assert!(parts.len() >= 2);
        assert!(parts.iter().all(|part| part.chars().count() <= 100));
        assert_eq!(
            parts.join(" ").split_whitespace().collect::<Vec<_>>(),
            text.split_whitespace().collect::<Vec<_>>()
        );
    }

    #[test]
    fn decodes_the_batched_rpc_audio_envelope() {
        let payload =
            ")]}'\n\n[[\"wrb.fr\",\"jQ1olc\",\"[\\\"aGVsbG8=\\\"]\",null,null,null,\"generic\"]]";
        assert_eq!(decode_audio(payload.as_bytes()).expect("audio"), b"hello");
    }
}
