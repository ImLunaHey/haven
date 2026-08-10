use serde_json::Value;

use crate::{config::ServiceKind, domain::CapabilityKind, integrations::ObservedCapability};

use super::super::capabilities::{boolean, number, push_number, push_text};

pub(in crate::integrations::service_monitor) fn parse_community(
    kind: ServiceKind,
    value: &Value,
) -> Option<Vec<ObservedCapability>> {
    use ServiceKind::*;

    let mut output = vec![boolean(CapabilityKind::Connectivity, true)];
    if parse_finance(&mut output, kind, value) {
        return Some(output);
    }
    match kind {
        SteamOnline => push_number(
            &mut output,
            value,
            &["/response/player_count"],
            CapabilityKind::Count,
            None,
        ),
        Lastfm => parse_lastfm(&mut output, value),
        Twitch | Youtube | Discogs | Reddit => parse_collection_count(&mut output, kind, value),
        Lichess => {
            let count = value
                .pointer("/playing")
                .and_then(Value::as_array)
                .map(Vec::len)
                .unwrap_or(0);
            output.push(number(CapabilityKind::Count, count as f64, None));
        }
        ChessCom => {
            push_text(&mut output, value, &["/username"], CapabilityKind::Text);
            push_number(
                &mut output,
                value,
                &["/player_id"],
                CapabilityKind::Count,
                None,
            );
        }
        Iss => push_number(
            &mut output,
            value,
            &["/number", "/timestamp"],
            CapabilityKind::Count,
            None,
        ),
        Opensky => push_array_count(&mut output, value, "/states"),
        UsgsEarthquakesFeed | Gdacs => push_array_count(&mut output, value, "/features"),
        _ => return None,
    }
    Some(output)
}

fn parse_finance(output: &mut Vec<ObservedCapability>, kind: ServiceKind, value: &Value) -> bool {
    let (pointers, unit): (&[&str], Option<&str>) = match kind {
        ServiceKind::Bitcoin => (&["/bpi/USD/rate_float", "/bitcoin/usd"], Some("USD")),
        ServiceKind::Coinbase => (&["/data/rates/USD", "/data/amount"], Some("USD")),
        ServiceKind::Openexchangerates => (&["/rates/GBP", "/rates/USD"], None),
        ServiceKind::AlphaVantage => (&["/Global Quote/05. price"], Some("USD")),
        ServiceKind::Etherscan => (&["/result"], Some("wei")),
        ServiceKind::Kraken => (&["/result/XXBTZUSD/c/0", "/result/XBTUSD/c/0"], Some("USD")),
        _ => return false,
    };
    push_number(output, value, pointers, CapabilityKind::Monetary, unit);
    true
}

fn parse_lastfm(output: &mut Vec<ObservedCapability>, value: &Value) {
    push_number(
        output,
        value,
        &["/recenttracks/@attr/total"],
        CapabilityKind::Count,
        None,
    );
    push_text(
        output,
        value,
        &["/recenttracks/track/0/name"],
        CapabilityKind::Media,
    );
}

fn parse_collection_count(output: &mut Vec<ObservedCapability>, kind: ServiceKind, value: &Value) {
    let count = match kind {
        ServiceKind::Twitch => value
            .pointer("/data")
            .and_then(Value::as_array)
            .map(Vec::len),
        ServiceKind::Youtube => value
            .pointer("/pageInfo/totalResults")
            .and_then(Value::as_u64)
            .map(|value| value as usize),
        ServiceKind::Discogs => value
            .pointer("/pagination/items")
            .and_then(Value::as_u64)
            .map(|value| value as usize),
        ServiceKind::Reddit => value
            .pointer("/data/dist")
            .and_then(Value::as_u64)
            .map(|value| value as usize),
        _ => None,
    };
    if let Some(count) = count {
        output.push(number(CapabilityKind::Count, count as f64, None));
    }
}

fn push_array_count(output: &mut Vec<ObservedCapability>, value: &Value, pointer: &str) {
    if let Some(values) = value.pointer(pointer).and_then(Value::as_array) {
        output.push(number(CapabilityKind::Count, values.len() as f64, None));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_currency_and_media_payloads() {
        let bitcoin = serde_json::json!({"bpi":{"USD":{"rate_float":68421.5}}});
        assert_eq!(
            parse_community(ServiceKind::Bitcoin, &bitcoin)
                .unwrap()
                .len(),
            2
        );

        let lastfm =
            serde_json::json!({"recenttracks":{"@attr":{"total":"42"},"track":[{"name":"Song"}]}});
        assert_eq!(
            parse_community(ServiceKind::Lastfm, &lastfm).unwrap().len(),
            3
        );
    }

    #[test]
    fn counts_collection_payloads() {
        let value = serde_json::json!({"features": [{}, {}, {}]});
        let output = parse_community(ServiceKind::UsgsEarthquakesFeed, &value).unwrap();
        assert_eq!(output.len(), 2);
    }
}
