use crate::{
    config::Config,
    domain::{ActivityEntry, HouseholdContext, HouseholdMode},
    household_presence::quiet_period_label,
    seed, storage,
};
use anyhow::Context;
use argon2::{
    Argon2, PasswordHasher,
    password_hash::{SaltString, rand_core::OsRng},
};
use chrono::Utc;
use lucid_auth::{
    AuthConfig as LucidAuthConfig, AuthService, AuthStore, HashedPasswordUser, MemoryStore,
    PasskeyConfig, PwnedPasswordsChecker, postgres::PostgresStore,
};
use sqlx::{PgPool, postgres::PgPoolOptions};
use std::{collections::VecDeque, path::PathBuf, sync::Arc};
use uuid::Uuid;

pub(crate) struct Bootstrap {
    pub(crate) config: Config,
    pub(crate) config_path: Option<PathBuf>,
    pub(crate) pool: Option<PgPool>,
    pub(crate) auth: Arc<AuthService>,
    pub(crate) snapshot: storage::PlatformSnapshot,
    pub(crate) initial_activity: VecDeque<ActivityEntry>,
    pub(crate) initial_context: HouseholdContext,
    pub(crate) previous_checkpoint_at: Option<chrono::DateTime<Utc>>,
}

pub(crate) async fn initialize() -> anyhow::Result<Option<Bootstrap>> {
    if hash_password_requested()? {
        return Ok(None);
    }

    let recovery_username = owner_recovery_username()?;
    let (config, config_path) = load_config()?;
    let pool = connect_database(&config).await?;
    let auth = initialize_auth(pool.as_ref(), &config.auth).await?;
    if let Some(username) = recovery_username {
        anyhow::ensure!(
            pool.is_some(),
            "local owner recovery requires a configured PostgreSQL database"
        );
        let password = rpassword::prompt_password("New temporary password: ")?;
        let confirmation = rpassword::prompt_password("Confirm temporary password: ")?;
        anyhow::ensure!(password == confirmation, "passwords do not match");
        auth.local_recover_sole_owner(&username, password).await?;
        println!("Recovered sole owner '{username}'. Sign in and choose a private password.");
        return Ok(None);
    }
    let previous_checkpoint_at = load_previous_checkpoint(pool.as_ref()).await?;
    let snapshot = load_snapshot(pool.as_ref()).await?;
    let initial_activity = initial_activity(snapshot.activity.clone());
    let initial_context = initial_context(
        snapshot.context.clone(),
        config.household.away_grace_seconds,
    );

    Ok(Some(Bootstrap {
        config,
        config_path,
        pool,
        auth,
        snapshot,
        initial_activity,
        initial_context,
        previous_checkpoint_at,
    }))
}

async fn initialize_auth(
    pool: Option<&PgPool>,
    config: &crate::config::AuthConfig,
) -> anyhow::Result<Arc<AuthService>> {
    let store: Arc<dyn AuthStore> = if let Some(pool) = pool {
        let store = PostgresStore::new(pool.clone());
        store.migrate().await?;
        Arc::new(store)
    } else {
        Arc::new(MemoryStore::default())
    };
    let secret = if config.enabled {
        config.secret.as_bytes().to_vec()
    } else {
        vec![0_u8; 32]
    };
    let mut auth_config = LucidAuthConfig::new(secret)?;
    auth_config.session_ttl = chrono::Duration::hours(config.session_hours);
    auth_config.cookie_secure = config.secure_cookies;
    auth_config.allow_anonymous = config.allow_anonymous;
    auth_config.development_bypass = !config.enabled;
    auth_config.max_attempts = config.max_attempts;
    auth_config.max_ip_attempts = config.max_ip_attempts;
    auth_config.lockout_window = chrono::Duration::seconds(config.lockout_seconds);
    auth_config.step_up_ttl = chrono::Duration::minutes(config.step_up_minutes);
    if config.enabled && config.check_breached_passwords {
        auth_config.password_breach_checker = Some(Arc::new(PwnedPasswordsChecker::new()?));
    }
    auth_config.passkeys = config
        .passkey_rp_id
        .as_ref()
        .zip(config.passkey_origin.as_ref())
        .map(|(rp_id, rp_origin)| PasskeyConfig {
            rp_id: rp_id.clone(),
            rp_origin: rp_origin.clone(),
            rp_name: config.passkey_rp_name.clone(),
        });
    auth_config.required_mfa_roles = config
        .mfa_required_roles
        .iter()
        .map(|role| match role {
            crate::domain::UserRole::Owner => "owner",
            crate::domain::UserRole::Member => "member",
            crate::domain::UserRole::Viewer => "viewer",
        })
        .map(str::to_owned)
        .collect();
    let auth = Arc::new(AuthService::new(store, auth_config));
    for user in &config.users {
        let role = match user.role {
            crate::domain::UserRole::Owner => "owner",
            crate::domain::UserRole::Member => "member",
            crate::domain::UserRole::Viewer => "viewer",
        };
        auth.provision_password_hash_user(HashedPasswordUser {
            username: user.username.clone(),
            name: user.name.clone(),
            email: None,
            password_hash: user.password_hash.clone(),
            role: role.into(),
            must_change_password: user.must_change_password,
        })
        .await?;
    }
    Ok(auth)
}

async fn load_previous_checkpoint(
    pool: Option<&PgPool>,
) -> anyhow::Result<Option<chrono::DateTime<Utc>>> {
    let Some(pool) = pool else {
        return Ok(None);
    };
    Ok(storage::last_saved_at(pool).await?)
}

fn hash_password_requested() -> anyhow::Result<bool> {
    if !std::env::args().any(|argument| argument == "--hash-password") {
        return Ok(false);
    }
    anyhow::ensure!(
        !std::env::args().any(|argument| argument == "--recover-owner"),
        "--hash-password and --recover-owner cannot be used together"
    );
    let password = rpassword::prompt_password("Password: ")?;
    anyhow::ensure!(!password.is_empty(), "password cannot be empty");
    let salt = SaltString::generate(&mut OsRng);
    let hash = Argon2::default()
        .hash_password(password.as_bytes(), &salt)
        .map_err(|error| anyhow::anyhow!(error.to_string()))?;
    println!("{hash}");
    Ok(true)
}

fn owner_recovery_username() -> anyhow::Result<Option<String>> {
    let mut arguments = std::env::args();
    let mut username = None;
    while let Some(argument) = arguments.next() {
        if argument != "--recover-owner" {
            continue;
        }
        anyhow::ensure!(
            username.is_none(),
            "--recover-owner may be provided only once"
        );
        let value = arguments
            .next()
            .context("--recover-owner requires a username")?;
        anyhow::ensure!(
            !value.starts_with('-'),
            "--recover-owner requires a username"
        );
        username = Some(value);
    }
    Ok(username)
}

fn load_config() -> anyhow::Result<(Config, Option<PathBuf>)> {
    let (config, config_path) = Config::load()?;
    tracing_subscriber::fmt()
        .with_env_filter(tracing_subscriber::EnvFilter::new(&config.logging.filter))
        .init();
    if let Some(path) = &config_path {
        tracing::info!(path = %path.display(), "configuration loaded");
    } else {
        tracing::warn!("haven.toml not found; using safe defaults");
    }
    Ok((config, config_path))
}

async fn connect_database(config: &Config) -> anyhow::Result<Option<PgPool>> {
    let Some(url) = config.database.url.as_deref() else {
        return Ok(None);
    };
    let pool = PgPoolOptions::new()
        .max_connections(8)
        .acquire_timeout(std::time::Duration::from_secs(3))
        .connect(url)
        .await;
    match pool {
        Ok(pool) => {
            sqlx::migrate!("./migrations").run(&pool).await?;
            Ok(Some(pool))
        }
        Err(error) => Err(error).context(
            "configured PostgreSQL is unavailable; start it or remove database.url to use in-memory mode",
        ),
    }
}

async fn load_snapshot(pool: Option<&PgPool>) -> anyhow::Result<storage::PlatformSnapshot> {
    let fallback = default_snapshot();
    let Some(pool) = pool else {
        return Ok(fallback);
    };
    Ok(storage::load(pool).await?.unwrap_or(fallback))
}

fn default_snapshot() -> storage::PlatformSnapshot {
    let (home, scenes, automations) = seed::initial();
    storage::PlatformSnapshot {
        home,
        scenes,
        automations,
        runs: VecDeque::new(),
        notifications: VecDeque::new(),
        activity: VecDeque::new(),
        context: None,
        calendar: vec![],
        todos: vec![],
        scene_restore_points: Default::default(),
        certifications: VecDeque::new(),
        pending_automations: VecDeque::new(),
        energy_tariff: Default::default(),
    }
}

fn initial_activity(activity: VecDeque<ActivityEntry>) -> VecDeque<ActivityEntry> {
    if !activity.is_empty() {
        return activity;
    }
    VecDeque::from([ActivityEntry {
        id: Uuid::new_v4(),
        kind: "system".into(),
        title: "Haven is looking after your home".into(),
        reason: "Automation monitoring is active.".into(),
        outcome: "Monitoring your connected and virtual devices".into(),
        created_at: Utc::now(),
    }])
}

fn initial_context(context: Option<HouseholdContext>, away_grace_seconds: i64) -> HouseholdContext {
    context.unwrap_or_else(|| HouseholdContext {
        mode: HouseholdMode::Home,
        occupied_rooms: vec![],
        people: vec![],
        evidence: "Presence sensors are warming up.".into(),
        next_action: format!(
            "Haven will switch to Away after {} of quiet.",
            quiet_period_label(away_grace_seconds)
        ),
        since: Utc::now(),
        manual_until: None,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn configured_database_failure_stops_startup() {
        let mut config = Config::default();
        config.database.url = Some("postgres://haven:haven@127.0.0.1:1/haven".into());

        let error = connect_database(&config)
            .await
            .expect_err("a configured database must not silently fall back to memory");

        assert!(
            error
                .to_string()
                .contains("configured PostgreSQL is unavailable")
        );
    }

    #[test]
    fn initial_activity_preserves_persisted_history() {
        let persisted = VecDeque::from([ActivityEntry {
            id: Uuid::nil(),
            kind: "scene".into(),
            title: "Movie Night".into(),
            reason: "Manual request".into(),
            outcome: "Applied".into(),
            created_at: Utc::now(),
        }]);

        assert_eq!(
            initial_activity(persisted.clone()).front().unwrap().id,
            Uuid::nil()
        );
    }

    #[test]
    fn initial_context_explains_the_configured_away_delay() {
        let context = initial_context(None, 120);

        assert_eq!(context.mode, HouseholdMode::Home);
        assert!(context.next_action.contains("2 minutes"));
    }
}
