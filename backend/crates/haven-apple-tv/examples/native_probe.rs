use haven_apple_tv::{Client, Command, CredentialStore, Protocol, discover};
use std::{path::PathBuf, time::Duration};

#[tokio::main(flavor = "current_thread")]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let backend = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../..");
    let store = CredentialStore::load_with_legacy_import(
        backend.join("data/apple-tv-native.json"),
        backend.join("data/apple-tv.json"),
    )
    .await?;
    let mut devices = discover(Duration::from_secs(5)).await?;
    store.apply_to(&mut devices);
    for device in &devices {
        let services = device
            .services
            .iter()
            .map(|service| format!("{}:{}", service.protocol.as_str(), service.paired))
            .collect::<Vec<_>>()
            .join(",");
        println!(
            "{}\t{}\t{}\t{}",
            device.name, device.address, device.model, services
        );
    }
    let device = devices
        .iter()
        .find(|device| {
            device
                .service(Protocol::Companion)
                .is_some_and(|service| service.paired)
        })
        .ok_or("no paired Companion device discovered")?;
    let mut client = Client::connect(device, &store).await?;
    let snapshot = client.snapshot().await?;
    println!(
        "connected\tpower={:?}\tvolume={:?}\tapps={}",
        snapshot.power,
        snapshot.volume,
        snapshot.apps.len()
    );
    if std::env::args().any(|argument| argument == "--launch-youtube") {
        client.execute(Command::LaunchApp("YouTube".into())).await?;
        println!("launched\tYouTube");
    }
    Ok(())
}
