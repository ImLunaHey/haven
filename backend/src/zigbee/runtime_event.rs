use crate::integrations::ObservedCapability;

#[derive(Debug)]
pub(crate) struct ObservationBatch {
    pub(crate) address: String,
    pub(crate) rssi: Option<i16>,
    pub(crate) observations: Vec<ObservedCapability>,
}

#[derive(Debug)]
pub(crate) enum RuntimeEvent {
    Observations(ObservationBatch),
    Availability { address: String, available: bool },
}
