mod request;
mod rtsp;

pub use request::{request_snapshot, request_stream};
pub use rtsp::{request_rtsp_snapshot, request_rtsp_stream};

pub fn camera_id(id: &str) -> String {
    format!("generic:{id}")
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn camera_ids_do_not_expose_snapshot_urls() {
        assert_eq!(camera_id("front-door"), "generic:front-door");
    }
}
