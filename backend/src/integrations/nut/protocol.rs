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
    reader
        .get_mut()
        .write_all(format!("LIST CMD {}\n", target.ups).as_bytes())
        .await
        .context("could not request NUT commands")?;
    let command_lines = read_list(&mut reader, &format!("END LIST CMD {}", target.ups)).await?;
    let commands = parse_commands(&command_lines, &target.ups)?;
    Ok(NutSnapshot {
        manufacturer: variables.get("device.mfr").cloned(),
        model: variables.get("device.model").cloned(),
        observations: state::observations(&variables, commands),
    })
}

pub(super) async fn command(target: &NutDeviceConfig, command: &str) -> Result<()> {
    ensure!(safe_command(command), "invalid NUT instant command");
    let mut reader = connect(target).await?;
    reader
        .get_mut()
        .write_all(format!("INSTCMD {} {command}\n", target.ups).as_bytes())
        .await
        .context("could not send NUT instant command")?;
    read_status(&mut reader, "instant command").await
}

async fn connect(target: &NutDeviceConfig) -> Result<BufReader<TcpStream>> {
    let stream = TcpStream::connect((&*target.host, target.port))
        .await
        .with_context(|| {
            format!(
                "could not connect to NUT at {}:{}",
                target.host, target.port
            )
        })?;
    let mut reader = BufReader::new(stream);
    if !target.username.is_empty() {
        reader
            .get_mut()
            .write_all(format!("USERNAME {}\n", target.username).as_bytes())
            .await
            .context("could not send NUT username")?;
        read_status(&mut reader, "username").await?;
        reader
            .get_mut()
            .write_all(format!("PASSWORD {}\n", target.password).as_bytes())
            .await
            .context("could not send NUT password")?;
        read_status(&mut reader, "password").await?;
    }
    Ok(reader)
}

async fn read_status(reader: &mut BufReader<TcpStream>, operation: &str) -> Result<()> {
    let mut line = String::new();
    let length = reader
        .read_line(&mut line)
        .await
        .context("could not read NUT status")?;
    ensure!(
        length > 0 && length <= MAX_LINE_BYTES,
        "invalid NUT {operation} response"
    );
    let line = line.trim_end_matches(['\r', '\n']);
    if line.starts_with("ERR ") {
        bail!("NUT {operation} failed: {line}");
    }
    ensure!(line == "OK", "unexpected NUT {operation} response");
    Ok(())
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

fn parse_commands(lines: &[String], ups: &str) -> Result<Vec<String>> {
    let mut commands = lines
        .iter()
        .filter_map(|line| line.strip_prefix("CMD "))
        .filter_map(|rest| rest.split_once(' '))
        .filter(|(name, command)| *name == ups && safe_command(command))
        .map(|(_, command)| command.to_owned())
        .collect::<Vec<_>>();
    commands.sort();
    commands.dedup();
    ensure!(
        commands.len() <= 256,
        "NUT returned too many instant commands"
    );
    Ok(commands)
}

fn safe_command(command: &str) -> bool {
    !command.is_empty()
        && command.len() <= 128
        && command.chars().all(|character| {
            character.is_ascii_alphanumeric() || matches!(character, '.' | '-' | '_')
        })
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

    async fn next_line(reader: &mut BufReader<TcpStream>) -> String {
        let mut line = String::new();
        assert!(reader.read_line(&mut line).await.expect("read NUT request") > 0);
        line
    }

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
            assert_eq!(next_line(&mut reader).await, "USERNAME haven\n");
            reader
                .get_mut()
                .write_all(b"OK\n")
                .await
                .expect("username OK");
            assert_eq!(next_line(&mut reader).await, "PASSWORD secret\n");
            reader
                .get_mut()
                .write_all(b"OK\n")
                .await
                .expect("password OK");
            assert_eq!(next_line(&mut reader).await, "LIST VAR main\n");
            reader.get_mut().write_all(b"BEGIN LIST VAR main\nVAR main device.mfr \"APC\"\nVAR main device.model \"Smart-UPS\"\nVAR main ups.status \"OL CHRG\"\nVAR main battery.charge \"100\"\nEND LIST VAR main\n").await.expect("write variables");
            assert_eq!(next_line(&mut reader).await, "LIST CMD main\n");
            reader.get_mut().write_all(b"BEGIN LIST CMD main\nCMD main beeper.toggle\nCMD main test.battery.start.quick\nEND LIST CMD main\n").await.expect("write commands");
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
        assert!(snapshot.observations.iter().any(|value| value.kind
            == crate::domain::CapabilityKind::UpsCommand
            && value.options == ["beeper.toggle", "test.battery.start.quick"]));
        server.await.expect("NUT server");
    }

    #[tokio::test]
    async fn executes_only_safe_advertised_command_shapes() {
        let listener = TcpListener::bind("127.0.0.1:0")
            .await
            .expect("bind NUT test");
        let address = listener.local_addr().expect("NUT test address");
        let server = tokio::spawn(async move {
            let (stream, _) = listener.accept().await.expect("NUT connection");
            let mut reader = BufReader::new(stream);
            assert_eq!(
                next_line(&mut reader).await,
                "INSTCMD main test.battery.start.quick\n"
            );
            reader
                .get_mut()
                .write_all(b"OK\n")
                .await
                .expect("command OK");
        });
        let target = NutDeviceConfig {
            host: address.ip().to_string(),
            port: address.port(),
            ups: "main".into(),
            ..NutDeviceConfig::default()
        };
        command(&target, "test.battery.start.quick")
            .await
            .expect("command");
        server.await.expect("NUT server");
        assert!(command(&target, "shutdown.return\nLIST UPS").await.is_err());
    }
}
