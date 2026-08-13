# haven-apple-tv

An in-process Rust library for discovering, pairing, and controlling Apple TV devices on a local network. It does not invoke Python, `pyatv`, a command-line helper, or a sidecar service.

The crate currently provides:

- Bonjour discovery for Companion, AirPlay, and RAOP advertisements
- HAP Pair Setup and Pair Verify for the Companion remote-control role
- encrypted Companion framing and OPACK messages
- power, volume, playback, navigation, installed-app, and app-launch commands
- a private JSON credential store with one-time import of compatible legacy credentials

```rust,no_run
use haven_apple_tv::{Client, CredentialStore, discover};
use std::{path::Path, time::Duration};

# async fn example() -> Result<(), Box<dyn std::error::Error>> {
let mut devices = discover(Duration::from_secs(5)).await?;
let store = CredentialStore::load(Path::new("apple-tv-credentials.json")).await?;
store.apply_to(&mut devices);

if let Some(device) = devices.first() {
    let mut client = Client::connect(device, &store).await?;
    let snapshot = client.snapshot().await?;
    println!("power: {:?}, apps: {}", snapshot.power, snapshot.apps.len());
}
# Ok(())
# }
```

Fresh pairing currently provisions the Companion remote-control role. AirPlay streaming and live now-playing metadata are not yet implemented. The crate is independent of Haven's application model; Haven consumes it through its public API like any other Rust application can.

The repository does not yet declare a software license. Choose and add one before publishing the crate.
