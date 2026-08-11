use matter_codec::Value;

const BASIC_INFORMATION_CLUSTER: u32 = 0x0028;
const VENDOR_NAME: u32 = 0x0001;
const PRODUCT_NAME: u32 = 0x0003;
const NODE_LABEL: u32 = 0x0005;

#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct DeviceIdentity {
    node_label: Option<String>,
    vendor_name: Option<String>,
    product_name: Option<String>,
}

impl DeviceIdentity {
    pub(super) fn observe(&mut self, endpoint: u16, cluster: u32, attribute: u32, value: &Value) {
        if endpoint != 0 || cluster != BASIC_INFORMATION_CLUSTER {
            return;
        }
        let Some(value) = text(value) else {
            return;
        };
        match attribute {
            VENDOR_NAME => self.vendor_name = Some(value),
            PRODUCT_NAME => self.product_name = Some(value),
            NODE_LABEL => self.node_label = Some(value),
            _ => {}
        }
    }

    pub(super) fn name(&self, label: Option<&str>, node_id: u64) -> String {
        label
            .and_then(clean)
            .or_else(|| self.node_label.clone())
            .or_else(|| self.product_name.clone())
            .unwrap_or_else(|| format!("Matter device {:08X}", node_id as u32))
    }

    pub(super) fn manufacturer(&self, vendor_id: Option<u16>) -> Option<String> {
        self.vendor_name
            .clone()
            .or_else(|| vendor_id.map(|vendor| format!("Matter vendor {vendor}")))
    }

    pub(super) fn model(&self, product_id: Option<u16>) -> Option<String> {
        self.product_name
            .clone()
            .or_else(|| product_id.map(|product| format!("Product {product}")))
    }
}

fn text(value: &Value) -> Option<String> {
    let Value::Utf8(value) = value else {
        return None;
    };
    clean(value)
}

fn clean(value: &str) -> Option<String> {
    let value = value.trim();
    (!value.is_empty() && value.len() <= 128 && !value.chars().any(char::is_control))
        .then(|| value.to_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_human_identity_from_the_root_basic_information_cluster() {
        let mut identity = DeviceIdentity::default();
        identity.observe(
            0,
            BASIC_INFORMATION_CLUSTER,
            VENDOR_NAME,
            &Value::Utf8("IKEA of Sweden".into()),
        );
        identity.observe(
            0,
            BASIC_INFORMATION_CLUSTER,
            PRODUCT_NAME,
            &Value::Utf8("GRILLPLATS".into()),
        );
        identity.observe(
            0,
            BASIC_INFORMATION_CLUSTER,
            NODE_LABEL,
            &Value::Utf8("Lounge socket".into()),
        );
        assert_eq!(identity.name(None, 0x1234), "Lounge socket");
        assert_eq!(
            identity.manufacturer(Some(0x117C)).as_deref(),
            Some("IKEA of Sweden")
        );
        assert_eq!(identity.model(Some(42)).as_deref(), Some("GRILLPLATS"));
    }

    #[test]
    fn keeps_the_owner_label_and_ignores_endpoint_product_descriptors() {
        let mut identity = DeviceIdentity::default();
        identity.observe(
            1,
            BASIC_INFORMATION_CLUSTER,
            PRODUCT_NAME,
            &Value::Utf8("Spoofed".into()),
        );
        assert_eq!(identity.name(Some("Desk lamp"), 0x1234), "Desk lamp");
        assert_eq!(
            identity.manufacturer(Some(0x117C)).as_deref(),
            Some("Matter vendor 4476")
        );
        assert_eq!(identity.model(Some(42)).as_deref(), Some("Product 42"));
    }
}
