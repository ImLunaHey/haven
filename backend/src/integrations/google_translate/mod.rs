mod client;
mod languages;
mod store;

pub(crate) use client::synthesize;
pub(crate) use languages::{LANGUAGES, TLD_OPTIONS, dialect, supported_language, valid_tld};
pub(crate) use store::GoogleTtsStore;
