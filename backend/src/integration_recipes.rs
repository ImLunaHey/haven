use std::{
    collections::{BTreeMap, HashSet},
    sync::OnceLock,
};

#[cfg(test)]
use anyhow::Context;
use anyhow::{Result, ensure};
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
    pub query: BTreeMap<String, String>,
    #[serde(default)]
    pub headers: BTreeMap<String, String>,
    #[serde(default)]
    pub response: ResponseKind,
    #[serde(default)]
    pub delivery: DeliveryKind,
    #[serde(default)]
    pub fields: Vec<FieldRecipe>,
    #[serde(default)]
    pub commands: Vec<CommandRecipe>,
    #[serde(default)]
    pub auto_map: bool,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct CommandRecipe {
    pub name: String,
    pub capability: CapabilityKind,
    pub options: Vec<String>,
    pub requests: BTreeMap<String, OperationRecipe>,
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct OperationRecipe {
    #[serde(default)]
    pub path: String,
    #[serde(default)]
    pub method: HttpMethod,
    #[serde(default)]
    pub body: Option<serde_json::Value>,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum HttpMethod {
    #[default]
    Get,
    Post,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ResponseKind {
    #[default]
    Json,
    Xml,
    Text,
}

#[derive(Debug, Clone, Copy, Default, Deserialize, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum DeliveryKind {
    #[default]
    Poll,
    Webhook,
}

#[derive(Debug, Clone, Default, Deserialize, PartialEq, Eq)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum AuthRecipe {
    #[default]
    Auto,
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
            Self::Auto | Self::None => true,
            Self::Bearer | Self::Header { .. } | Self::Query { .. } => !token.trim().is_empty(),
            Self::Basic => !username.trim().is_empty() && !password.trim().is_empty(),
        }
    }
}

#[derive(Debug, Clone, Deserialize, PartialEq, Eq)]
pub struct FieldRecipe {
    #[serde(default)]
    pub name: Option<String>,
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

#[derive(Debug, Deserialize)]
struct RecipeCatalogue {
    #[serde(default)]
    recipes: Vec<IntegrationRecipe>,
    #[serde(default)]
    families: Vec<RecipeFamily>,
}

#[derive(Debug, Deserialize)]
struct RecipeFamily {
    model: String,
    #[serde(default)]
    path: String,
    #[serde(default)]
    method: HttpMethod,
    #[serde(default)]
    auth: AuthRecipe,
    #[serde(default)]
    body: Option<serde_json::Value>,
    #[serde(default)]
    query: BTreeMap<String, String>,
    #[serde(default)]
    headers: BTreeMap<String, String>,
    #[serde(default)]
    response: ResponseKind,
    #[serde(default)]
    delivery: DeliveryKind,
    #[serde(default)]
    fields: Vec<FieldRecipe>,
    #[serde(default)]
    commands: Vec<CommandRecipe>,
    #[serde(default = "default_true")]
    auto_map: bool,
    providers: Vec<RecipeProvider>,
}

#[derive(Debug, Deserialize)]
struct RecipeProvider {
    domain: String,
    name: String,
}

const fn default_true() -> bool {
    true
}

pub fn all() -> &'static [IntegrationRecipe] {
    RECIPES
        .get_or_init(|| {
            let catalogue: RecipeCatalogue =
                serde_json::from_str(include_str!("integration_recipes.json"))
                    .expect("the compiled integration recipe catalogue must be valid");
            let mut recipes = catalogue.recipes;
            for family in catalogue.families {
                recipes.extend(
                    family
                        .providers
                        .into_iter()
                        .map(|provider| IntegrationRecipe {
                            domain: provider.domain,
                            manufacturer: provider.name.clone(),
                            name: provider.name,
                            model: family.model.clone(),
                            path: family.path.clone(),
                            method: family.method,
                            auth: family.auth.clone(),
                            body: family.body.clone(),
                            query: family.query.clone(),
                            headers: family.headers.clone(),
                            response: family.response,
                            delivery: family.delivery,
                            fields: family.fields.clone(),
                            commands: family.commands.clone(),
                            auto_map: family.auto_map,
                        }),
                );
            }
            recipes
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
            ensure!(
                field
                    .name
                    .as_ref()
                    .is_none_or(|name| !name.trim().is_empty() && name.len() <= 80),
                "recipe field name must be bounded"
            );
            ensure!(!field.pointers.is_empty(), "recipe field needs pointers");
            for pointer in &field.pointers {
                ensure!(
                    pointer.starts_with('/'),
                    "recipe JSON pointer must start with /"
                );
            }
        }
        let mut command_capabilities = Vec::new();
        for command in &recipe.commands {
            ensure!(
                !command.name.trim().is_empty() && command.name.len() <= 80,
                "recipe command name must be bounded"
            );
            ensure!(
                !command_capabilities.contains(&command.capability),
                "recipe command capabilities must be unique"
            );
            command_capabilities.push(command.capability.clone());
            ensure!(!command.options.is_empty(), "recipe command needs options");
            let option_set = command.options.iter().collect::<HashSet<_>>();
            ensure!(
                option_set.len() == command.options.len()
                    && command.options.iter().all(|option| {
                        !option.trim().is_empty() && command.requests.contains_key(option)
                    })
                    && command
                        .requests
                        .keys()
                        .all(|option| option_set.contains(option)),
                "recipe command options and requests must match"
            );
        }
    }
    Ok(())
}

#[cfg(test)]
fn load_for_test(contents: &str) -> Result<()> {
    serde_json::from_str::<RecipeCatalogue>(contents)
        .context("invalid integration recipe catalogue")
        .map(|_| ())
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
