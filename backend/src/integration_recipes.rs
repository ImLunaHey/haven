use std::{collections::HashSet, sync::OnceLock};

use anyhow::{Context, Result, ensure};
use serde::Deserialize;

use crate::domain::CapabilityKind;

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct IntegrationRecipe {
    pub domain: String,
    pub name: String,
    pub manufacturer: String,
    pub model: String,
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub method: HttpMethod,
    #[serde(default)]
    pub auth: AuthRecipe,
    #[serde(default)]
    pub body: Option<serde_json::Value>,
    #[serde(default)]
    pub fields: Vec<FieldRecipe>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HttpMethod {
    #[default]
    Get,
    Post,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthRecipe {
    #[default]
    None,
    Bearer,
    Basic,
    Header {
        name: String,
    },
    Query {
        name: String,
    },
}

impl AuthRecipe {
    pub fn credentials_present(&self, token: &str, username: &str, password: &str) -> bool {
        match self {
            Self::None => true,
            Self::Bearer | Self::Header { .. } | Self::Query { .. } => !token.trim().is_empty(),
            Self::Basic => !username.trim().is_empty() && !password.trim().is_empty(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct FieldRecipe {
    pub pointers: Vec<String>,
    pub capability: CapabilityKind,
    #[serde(default)]
    pub value: FieldValue,
    #[serde(default)]
    pub unit: Option<String>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum FieldValue {
    #[default]
    Number,
    Boolean,
    Text,
    Count,
}

static RECIPES: OnceLock<Vec<IntegrationRecipe>> = OnceLock::new();

pub fn all() -> &'static [IntegrationRecipe] {
    RECIPES
        .get_or_init(|| {
            serde_json::from_str(include_str!("integration_recipes.json"))
                .expect("the compiled integration recipe catalogue must be valid")
        })
        .as_slice()
}

pub fn find(domain: &str) -> Option<&'static IntegrationRecipe> {
    all().iter().find(|recipe| recipe.domain == domain)
}

pub fn validate_catalogue() -> Result<()> {
    let mut domains = HashSet::new();
    for recipe in all() {
        ensure!(
            !recipe.domain.is_empty()
                && recipe
                    .domain
                    .chars()
                    .all(|character| character.is_ascii_lowercase()
                        || character.is_ascii_digit()
                        || character == '_'),
            "invalid recipe domain '{}'",
            recipe.domain
        );
        ensure!(domains.insert(&recipe.domain), "duplicate recipe domain");
        ensure!(!recipe.name.trim().is_empty(), "recipe name is required");
        ensure!(
            !recipe.manufacturer.trim().is_empty() && !recipe.model.trim().is_empty(),
            "recipe identity is required"
        );
        for field in &recipe.fields {
            ensure!(!field.pointers.is_empty(), "recipe field needs pointers");
            for pointer in &field.pointers {
                ensure!(
                    pointer.starts_with('/'),
                    "recipe JSON pointer must start with /"
                );
            }
        }
    }
    Ok(())
}

pub fn load_for_test(contents: &str) -> Result<Vec<IntegrationRecipe>> {
    serde_json::from_str(contents).context("invalid integration recipe catalogue")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn compiled_catalogue_is_valid_and_unique() {
        validate_catalogue().unwrap();
        assert!(!all().is_empty());
    }

    #[test]
    fn malformed_catalogue_is_rejected_without_panicking() {
        assert!(load_for_test("not json").is_err());
    }
}
