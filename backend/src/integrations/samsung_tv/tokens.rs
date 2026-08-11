use anyhow::{Context, Result, ensure};
use serde::{Deserialize, Serialize};
use std::{
    collections::HashMap,
    path::{Path, PathBuf},
};

#[derive(Debug, Default, Serialize, Deserialize)]
#[serde(default)]
struct TokenDocument {
    version: u8,
    tokens: HashMap<String, String>,
}

#[derive(Debug, Default)]
pub(super) struct TokenCache {
    path: Option<PathBuf>,
    tokens: HashMap<String, String>,
}

impl TokenCache {
    pub async fn token(&mut self, path: &Path, id: &str) -> Result<Option<String>> {
        self.ensure_path(path).await?;
        Ok(self.tokens.get(id).cloned())
    }

    pub async fn count(&mut self, path: &Path) -> Result<usize> {
        self.ensure_path(path).await?;
        Ok(self.tokens.len())
    }

    pub async fn remember(&mut self, path: &Path, id: &str, token: String) -> Result<()> {
        ensure!(
            !token.is_empty() && token.len() <= 512,
            "invalid Samsung TV token"
        );
        self.ensure_path(path).await?;
        self.tokens.insert(id.to_owned(), token);
        self.save(path).await
    }

    pub async fn forget(&mut self, path: &Path, id: &str) -> Result<()> {
        self.ensure_path(path).await?;
        self.tokens.remove(id);
        self.save(path).await
    }

    async fn ensure_path(&mut self, path: &Path) -> Result<()> {
        if self.path.as_deref() == Some(path) {
            return Ok(());
        }
        self.tokens = load(path).await?;
        self.path = Some(path.to_owned());
        Ok(())
    }

    async fn save(&self, path: &Path) -> Result<()> {
        if let Some(parent) = path
            .parent()
            .filter(|parent| !parent.as_os_str().is_empty())
        {
            tokio::fs::create_dir_all(parent).await?;
        }
        let document = TokenDocument {
            version: 1,
            tokens: self.tokens.clone(),
        };
        let bytes = serde_json::to_vec_pretty(&document)?;
        let temporary = path.with_extension("tmp");
        tokio::fs::write(&temporary, bytes).await?;
        restrict_permissions(&temporary).await?;
        tokio::fs::rename(&temporary, path).await?;
        Ok(())
    }
}

async fn load(path: &Path) -> Result<HashMap<String, String>> {
    let bytes = match tokio::fs::read(path).await {
        Ok(bytes) => bytes,
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => return Ok(HashMap::new()),
        Err(error) => return Err(error).context("could not read Samsung TV token store"),
    };
    ensure!(
        bytes.len() <= 64 * 1024,
        "Samsung TV token store is too large"
    );
    let document: TokenDocument =
        serde_json::from_slice(&bytes).context("Samsung TV token store is invalid")?;
    ensure!(
        document.version == 1,
        "unsupported Samsung TV token-store version"
    );
    ensure!(
        document.tokens.len() <= 256
            && document.tokens.iter().all(|(id, token)| !id.is_empty()
                && id.len() <= 128
                && !token.is_empty()
                && token.len() <= 512),
        "Samsung TV token store contains invalid entries"
    );
    Ok(document.tokens)
}

#[cfg(unix)]
async fn restrict_permissions(path: &Path) -> Result<()> {
    use std::os::unix::fs::PermissionsExt;
    tokio::fs::set_permissions(path, std::fs::Permissions::from_mode(0o600)).await?;
    Ok(())
}

#[cfg(not(unix))]
async fn restrict_permissions(_path: &Path) -> Result<()> {
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn tokens_survive_cache_reloads_without_entering_public_settings() {
        let root =
            std::env::temp_dir().join(format!("haven-samsung-token-{}", uuid::Uuid::new_v4()));
        let path = root.join("tokens.json");
        let mut cache = TokenCache::default();
        cache
            .remember(&path, "tv", "private-token".into())
            .await
            .expect("save");
        let mut reloaded = TokenCache::default();
        assert_eq!(
            reloaded.token(&path, "tv").await.expect("load").as_deref(),
            Some("private-token")
        );
        reloaded.forget(&path, "tv").await.expect("forget");
        assert_eq!(reloaded.count(&path).await.expect("count"), 0);
        let _ = tokio::fs::remove_dir_all(root).await;
    }

    #[tokio::test]
    async fn malformed_stores_fail_closed() {
        let path = std::env::temp_dir().join(format!(
            "haven-samsung-invalid-{}.json",
            uuid::Uuid::new_v4()
        ));
        tokio::fs::write(&path, b"not json").await.expect("write");
        assert!(TokenCache::default().token(&path, "tv").await.is_err());
        let _ = tokio::fs::remove_file(path).await;
    }
}
