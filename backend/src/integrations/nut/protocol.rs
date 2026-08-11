use super::{NutSnapshot, state};
use crate::config::NutDeviceConfig;
use anyhow::{Context, Result, bail, ensure};
use std::collections::HashMap;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::TcpStream,
};

const MAX_LINES: usize = 1024;
const MAX_LINE_BYTES: usize = 8192;

pub(super) async fn poll(target: &NutDeviceConfig) -> Result<NutSnapshot> {
    let mut reader = connect(target).await?;
    reader
        .get_mut()
        .write_all(format!("LIST VAR {}\n", target.ups).as_bytes())
        .await
        .context("could not request NUT variables")?;
    let lines = read_list(&mut reader, &format!("END LIST VAR {}", target.ups)).await?;
    let variables = parse_variables(&lines, &target.ups)?;
    Ok(NutSnapshot {
        manufacturer: variables.get("device.mfr").cloned(),
        model: variables.get("device.model").cloned(),
        observations: state::observations(&variables),
    })
}

async fn connect(target: &NutDeviceConfig) -> Result<BufReader<TcpStream>> {
    let mut stream = TcpStream::connect((&*target.host, target.port))
        .await
        .with_context(|| {
            format!(
                "could not connect to NUT at {}:{}",
                target.host, target.port
            )
        })?;
    if !target.username.is_empty() {
        stream
            .write_all(
                format!(
                    "USERNAME {}\nPASSWORD {}\n",
                    target.username, target.password
                )
                .as_bytes(),
            )
            .await
            .context("could not authenticate to NUT")?;
    }
    Ok(BufReader::new(stream))
}

async fn read_list(reader: &mut BufReader<TcpStream>, ending: &str) -> Result<Vec<String>> {
    let mut lines = Vec::new();
    loop {
        let mut line = String::new();
        let length = reader
            .read_line(&mut line)
            .await
            .context("could not read NUT response")?;
        ensure!(
            length > 0,
            "NUT closed the connection before ending its list"
        );
        ensure!(length <= MAX_LINE_BYTES, "NUT response line was too long");
        let line = line.trim_end_matches(['\r', '\n']).to_owned();
        if line.starts_with("ERR ") {
            bail!("NUT returned {line}");
        }
        let complete = line == ending;
        lines.push(line);
        ensure!(lines.len() <= MAX_LINES, "NUT response had too many lines");
        if complete {
            return Ok(lines);
        }
    }
}

fn parse_variables(lines: &[String], ups: &str) -> Result<HashMap<String, String>> {
    let mut variables = HashMap::new();
    for line in lines {
        let Some(rest) = line.strip_prefix("VAR ") else {
            continue;
        };
        let mut parts = rest.splitn(3, ' ');
        if parts.next() != Some(ups) {
            continue;
        }
        let key = parts.next().context("NUT variable name was missing")?;
        let value = unquote(parts.next().context("NUT variable value was missing")?)
            .context("NUT variable value was not quoted correctly")?;
        variables.insert(key.to_owned(), value);
    }
    ensure!(!variables.is_empty(), "NUT returned no variables for {ups}");
    Ok(variables)
}

fn unquote(value: &str) -> Option<String> {
    let value = value.strip_prefix('"')?.strip_suffix('"')?;
    let mut result = String::with_capacity(value.len());
    let mut escaped = false;
    for character in value.chars() {
        if escaped {
            result.push(character);
            escaped = false;
        } else if character == '\\' {
            escaped = true;
        } else {
            result.push(character);
        }
    }
    (!escaped).then_some(result)
}

#[cfg(test)]
mod tests {
    use super::*;
    use tokio::net::TcpListener;

    #[test]
    fn quoted_values_decode_protocol_escapes() {
        assert_eq!(
            unquote(r#""Smart\\UPS \"Rack\"""#).as_deref(),
            Some("Smart\\UPS \"Rack\"")
        );
        assert!(unquote("not-quoted").is_none());
    }

    #[tokio::test]
    async fn speaks_the_nut_list_protocol_with_authentication() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind NUT test");
        let address = listener.local_addr().expect("NUT test address");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("NUT connection");
            let mut reader = BufReader::new(stream);
            let mut request = String::new();
            while !request.ends_with("LIST VAR main\n") {
                assert!(
                    reader
                        .read_line(&mut request)
                        .await
                        .expect("read NUT request")
                        > 0
                );
            }
            assert_eq!(request, "USERNAME haven\nPASSWORD secret\nLIST VAR main\n");
            reader.get_mut().write_all(b"OK\nOK\nBEGIN LIST VAR main\nVAR main device.mfr \"APC\"\nVAR main device.model \"Smart-UPS\"\nVAR main ups.status \"OL CHRG\"\nVAR main battery.charge \"100\"\nEND LIST VAR main\n").await.expect("write NUT response");
        });
        let target = NutDeviceConfig {
            id: "rack".into(),
            name: "Rack UPS".into(),
            host: address.ip().to_string(),
            port: address.port(),
            ups: "main".into(),
            username: "haven".into(),
            password: "secret".into(),
        };
        let snapshot = poll(&target).await.expect("NUT snapshot");
        assert_eq!(snapshot.manufacturer.as_deref(), Some("APC"));
        assert_eq!(snapshot.model.as_deref(), Some("Smart-UPS"));
        assert!(snapshot.observations.iter().any(|value| value.kind
            == crate::domain::CapabilityKind::PowerDetected
            && value.value == crate::domain::CapabilityValue::Boolean(true)));
        server.await.expect("NUT server");
    }
}
