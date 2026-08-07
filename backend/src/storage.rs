use crate::domain::{Automation, Home, Scene};
use serde::{Deserialize, Serialize};
use sqlx::PgPool;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PlatformSnapshot {
    pub home: Home,
    pub scenes: Vec<Scene>,
    pub automations: Vec<Automation>,
}

pub async fn load(pool: &PgPool) -> Result<Option<PlatformSnapshot>, sqlx::Error> {
    let document = sqlx::query_scalar::<_, serde_json::Value>(
        "SELECT document FROM platform_snapshots WHERE snapshot_key = 'primary'",
    )
    .fetch_optional(pool)
    .await?;
    document
        .map(serde_json::from_value)
        .transpose()
        .map_err(|error| sqlx::Error::Decode(Box::new(error)))
}

pub async fn save(pool: &PgPool, snapshot: &PlatformSnapshot) -> Result<(), sqlx::Error> {
    let document =
        serde_json::to_value(snapshot).map_err(|error| sqlx::Error::Encode(Box::new(error)))?;
    sqlx::query(
        "INSERT INTO platform_snapshots (snapshot_key, document, updated_at) VALUES ('primary', $1, now()) ON CONFLICT (snapshot_key) DO UPDATE SET document = EXCLUDED.document, updated_at = EXCLUDED.updated_at",
    )
    .bind(document)
    .execute(pool)
    .await?;
    Ok(())
}
