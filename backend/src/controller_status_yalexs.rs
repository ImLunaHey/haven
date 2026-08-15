use crate::{AppState, IntegrationControllerStatus, integrations::yalexs::Brand};

pub(crate) async fn status(state: &AppState, brand: Brand) -> IntegrationControllerStatus {
    let config = match brand {
        Brand::August => state.config.load().august.clone(),
        Brand::Yale => state.config.load().yale.clone(),
    };
    let runtime_status = match brand {
        Brand::August => state.august_status.read().await.clone(),
        Brand::Yale => state.yale_status.read().await.clone(),
    };
    let name = match brand {
        Brand::August => "August",
        Brand::Yale => "Yale Home",
    };
    IntegrationControllerStatus {
        id: brand.id().into(),
        name: name.into(),
        enabled: config.enabled,
        status: runtime_status,
        detail: if config.connected() {
            format!("{name} account connected with official OAuth access.")
        } else {
            format!("Complete {name} OAuth authorization to connect access devices.")
        },
    }
}
