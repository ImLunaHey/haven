use esphome_native_api::parser::ProtoMessage;

mod discovery;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EntityKind {
    BinarySensor,
    Cover,
    Fan,
    Light,
    Sensor,
    Switch,
    TextSensor,
    Climate,
    Number,
    Select,
    Lock,
    Button,
    MediaPlayer,
    Alarm,
    Text,
    Date,
    Time,
    Event,
    Valve,
    DateTime,
    Update,
}

impl EntityKind {
    pub fn slug(self) -> &'static str {
        match self {
            Self::BinarySensor => "binary-sensor",
            Self::Cover => "cover",
            Self::Fan => "fan",
            Self::Light => "light",
            Self::Sensor => "sensor",
            Self::Switch => "switch",
            Self::TextSensor => "text-sensor",
            Self::Climate => "climate",
            Self::Number => "number",
            Self::Select => "select",
            Self::Lock => "lock",
            Self::Button => "button",
            Self::MediaPlayer => "media-player",
            Self::Alarm => "alarm",
            Self::Text => "text",
            Self::Date => "date",
            Self::Time => "time",
            Self::Event => "event",
            Self::Valve => "valve",
            Self::DateTime => "datetime",
            Self::Update => "update",
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct Entity {
    pub key: u32,
    pub device_id: u32,
    pub kind: EntityKind,
    pub object_id: String,
    pub name: String,
    pub device_class: String,
    pub unit: Option<String>,
    pub options: Vec<String>,
    pub features: u32,
}

pub fn entity_from_message(message: &ProtoMessage) -> Option<Entity> {
    discovery::actuators(message)
        .or_else(|| discovery::sensors(message))
        .or_else(|| discovery::controls(message))
        .or_else(|| discovery::security_and_media(message))
        .or_else(|| discovery::temporal(message))
        .or_else(|| discovery::events(message))
}

#[allow(clippy::too_many_arguments)]
pub(super) fn entity(
    key: u32,
    device_id: u32,
    kind: EntityKind,
    object_id: &str,
    name: &str,
    device_class: &str,
    unit: Option<String>,
    options: Vec<String>,
    features: u32,
) -> Entity {
    Entity {
        key,
        device_id,
        kind,
        object_id: object_id.into(),
        name: if name.trim().is_empty() {
            object_id.replace('_', " ")
        } else {
            name.into()
        },
        device_class: device_class.to_ascii_lowercase(),
        unit,
        options,
        features,
    }
}

pub(super) fn optional(value: &str) -> Option<String> {
    (!value.is_empty()).then(|| value.to_owned())
}
pub(super) fn feature_bits(values: &[(bool, u32)]) -> u32 {
    values
        .iter()
        .filter(|(enabled, _)| *enabled)
        .map(|(_, bit)| *bit)
        .sum()
}
pub(super) fn color_features(modes: &[i32]) -> u32 {
    modes.iter().fold(0, |features, mode| {
        features | u32::try_from(*mode).unwrap_or_default()
    })
}
