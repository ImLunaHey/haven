use anyhow::{Context, Result};
use serde::Deserialize;

// Vendored from the official, machine-readable LIFX product registry:
// https://github.com/LIFX/products/blob/master/products.json
const PRODUCTS: &str = include_str!("products.json");

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ProductFeatures {
    pub color: bool,
    pub hev: bool,
    pub infrared: bool,
    pub multizone: bool,
    pub extended_multizone: bool,
    pub matrix: bool,
    pub relays: bool,
    pub buttons: bool,
    pub temperature_range: Option<[u16; 2]>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ProductProfile {
    pub vendor_name: String,
    pub product_name: String,
    pub features: ProductFeatures,
}

#[derive(Deserialize)]
struct Vendor {
    vid: u32,
    name: String,
    #[serde(default)]
    defaults: FeatureSet,
    products: Vec<Product>,
}

#[derive(Deserialize)]
struct Product {
    pid: u32,
    name: String,
    #[serde(default)]
    features: FeatureSet,
    #[serde(default)]
    upgrades: Vec<Upgrade>,
}

#[derive(Deserialize)]
struct Upgrade {
    major: u16,
    minor: u16,
    #[serde(default)]
    features: PartialFeatureSet,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct FeatureSet {
    #[serde(default)]
    color: bool,
    #[serde(default)]
    hev: bool,
    #[serde(default)]
    infrared: bool,
    #[serde(default)]
    multizone: bool,
    #[serde(default)]
    extended_multizone: bool,
    #[serde(default)]
    matrix: bool,
    #[serde(default)]
    relays: bool,
    #[serde(default)]
    buttons: bool,
    #[serde(default)]
    temperature_range: Option<[u16; 2]>,
}

#[derive(Debug, Clone, Default, Deserialize)]
struct PartialFeatureSet {
    color: Option<bool>,
    hev: Option<bool>,
    infrared: Option<bool>,
    multizone: Option<bool>,
    extended_multizone: Option<bool>,
    matrix: Option<bool>,
    relays: Option<bool>,
    buttons: Option<bool>,
    temperature_range: Option<[u16; 2]>,
}

pub fn lookup(
    vendor_id: u32,
    product_id: u32,
    firmware: Option<(u16, u16)>,
) -> Result<Option<ProductProfile>> {
    let vendors = serde_json::from_str::<Vec<Vendor>>(PRODUCTS)
        .context("bundled LIFX product registry is invalid")?;
    let Some(vendor) = vendors.into_iter().find(|vendor| vendor.vid == vendor_id) else {
        return Ok(None);
    };
    let Some(product) = vendor
        .products
        .into_iter()
        .find(|product| product.pid == product_id)
    else {
        return Ok(None);
    };
    let mut features = merge_defaults(vendor.defaults, product.features);
    if let Some(version) = firmware {
        let mut upgrades = product
            .upgrades
            .into_iter()
            .filter(|upgrade| version >= (upgrade.major, upgrade.minor))
            .collect::<Vec<_>>();
        upgrades.sort_by_key(|upgrade| (upgrade.major, upgrade.minor));
        for upgrade in upgrades {
            apply_upgrade(&mut features, upgrade.features);
        }
    }
    Ok(Some(ProductProfile {
        vendor_name: vendor.name,
        product_name: product.name,
        features: features.into(),
    }))
}

fn merge_defaults(defaults: FeatureSet, product: FeatureSet) -> FeatureSet {
    FeatureSet {
        color: product.color || defaults.color,
        hev: product.hev || defaults.hev,
        infrared: product.infrared || defaults.infrared,
        multizone: product.multizone || defaults.multizone,
        extended_multizone: product.extended_multizone || defaults.extended_multizone,
        matrix: product.matrix || defaults.matrix,
        relays: product.relays || defaults.relays,
        buttons: product.buttons || defaults.buttons,
        temperature_range: product.temperature_range.or(defaults.temperature_range),
    }
}

fn apply_upgrade(features: &mut FeatureSet, upgrade: PartialFeatureSet) {
    if let Some(value) = upgrade.color {
        features.color = value;
    }
    if let Some(value) = upgrade.hev {
        features.hev = value;
    }
    if let Some(value) = upgrade.infrared {
        features.infrared = value;
    }
    if let Some(value) = upgrade.multizone {
        features.multizone = value;
    }
    if let Some(value) = upgrade.extended_multizone {
        features.extended_multizone = value;
    }
    if let Some(value) = upgrade.matrix {
        features.matrix = value;
    }
    if let Some(value) = upgrade.relays {
        features.relays = value;
    }
    if let Some(value) = upgrade.buttons {
        features.buttons = value;
    }
    if let Some(value) = upgrade.temperature_range {
        features.temperature_range = Some(value);
    }
}

impl From<FeatureSet> for ProductFeatures {
    fn from(value: FeatureSet) -> Self {
        Self {
            color: value.color,
            hev: value.hev,
            infrared: value.infrared,
            multizone: value.multizone,
            extended_multizone: value.extended_multizone,
            matrix: value.matrix,
            relays: value.relays,
            buttons: value.buttons,
            temperature_range: value.temperature_range,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_current_clean_and_switch_products() {
        let clean = lookup(1, 90, Some((3, 90)))
            .expect("registry")
            .expect("Clean");
        assert_eq!(clean.product_name, "LIFX Clean A19 1100lm");
        assert!(clean.features.hev);
        assert!(clean.features.color);

        let switch = lookup(1, 70, None).expect("registry").expect("Switch");
        assert!(switch.features.relays);
        assert!(switch.features.buttons);
        assert!(!switch.features.color);
    }

    #[test]
    fn applies_firmware_feature_upgrades_in_version_order() {
        let old = lookup(1, 32, Some((2, 76)))
            .expect("registry")
            .expect("LIFX Z");
        let upgraded = lookup(1, 32, Some((2, 77)))
            .expect("registry")
            .expect("LIFX Z");
        assert!(!old.features.extended_multizone);
        assert!(upgraded.features.extended_multizone);
    }

    #[test]
    fn unknown_products_remain_probeable_instead_of_failing() {
        assert!(lookup(1, u32::MAX, None).expect("registry").is_none());
    }
}
