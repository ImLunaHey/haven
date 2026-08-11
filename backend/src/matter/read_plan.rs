use matter_controller::ReadPath;

pub(super) fn capability_paths() -> Vec<ReadPath> {
    vec![
        ReadPath::concrete(0, 0x0028, 0x0001),
        ReadPath::concrete(0, 0x0028, 0x0003),
        ReadPath::concrete(0, 0x0028, 0x0005),
        ReadPath::new(None, Some(0x0400), Some(0x0000)),
        ReadPath::new(None, Some(0x0402), Some(0x0000)),
        ReadPath::new(None, Some(0x0403), Some(0x0000)),
        ReadPath::new(None, Some(0x0404), Some(0x0000)),
        ReadPath::new(None, Some(0x0405), Some(0x0000)),
        ReadPath::new(None, Some(0x0406), Some(0x0000)),
        ReadPath::new(None, Some(0x040D), Some(0x0000)),
        ReadPath::new(None, Some(0x042A), Some(0x0000)),
        ReadPath::new(None, Some(0x0006), Some(0x0000)),
        ReadPath::new(None, Some(0x0008), Some(0x0000)),
        ReadPath::new(None, Some(0x003B), Some(0x0000)),
        ReadPath::new(None, Some(0x0045), Some(0x0000)),
        ReadPath::new(None, Some(0x005B), Some(0x0000)),
        ReadPath::new(None, Some(0x002F), Some(0x000C)),
        ReadPath::new(None, Some(0x0101), Some(0x0000)),
        ReadPath::new(None, Some(0x0201), Some(0x0000)),
        ReadPath::new(None, Some(0x0201), Some(0x0011)),
        ReadPath::new(None, Some(0x0201), Some(0x0012)),
        ReadPath::new(None, Some(0x0300), Some(0x0007)),
        ReadPath::new(None, Some(0x0090), Some(0x0004)),
        ReadPath::new(None, Some(0x0090), Some(0x0005)),
        ReadPath::new(None, Some(0x0090), Some(0x0008)),
        ReadPath::new(None, Some(0x0090), Some(0x0009)),
        ReadPath::new(None, Some(0x0090), Some(0x000A)),
        ReadPath::new(None, Some(0x0090), Some(0x000B)),
        ReadPath::new(None, Some(0x0090), Some(0x000C)),
        ReadPath::new(None, Some(0x0090), Some(0x000D)),
        ReadPath::new(None, Some(0x0090), Some(0x000E)),
        ReadPath::new(None, Some(0x0090), Some(0x0011)),
        ReadPath::new(None, Some(0x0091), Some(0x0001)),
        ReadPath::new(None, Some(0x0091), Some(0x0002)),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn capability_plan_avoids_a_fully_wildcard_request() {
        let paths = capability_paths();

        assert!(!paths.is_empty());
        assert!(paths.iter().all(|path| path.attribute.is_some()));
        assert!(paths.iter().all(|path| path.cluster.is_some()));
    }

    #[test]
    fn capability_plan_includes_motion_and_light_state() {
        let paths = capability_paths();

        assert!(includes(&paths, 0x0406, 0x0000));
        assert!(includes(&paths, 0x0400, 0x0000));
        assert!(!paths.iter().any(|path| {
            path.endpoint.is_none() && path.cluster.is_none() && path.attribute.is_none()
        }));
    }

    fn includes(paths: &[ReadPath], cluster: u32, attribute: u32) -> bool {
        paths.iter().any(|path| {
            path.endpoint.is_none()
                && path.attribute == Some(attribute)
                && path.cluster == Some(cluster)
        })
    }
}
