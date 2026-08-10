use uuid::Uuid;

use crate::domain::{CapabilityKind, CapabilityValue, Home, Scene, SceneAction};

struct SceneTargets {
    floor: Uuid,
    floor_brightness: Uuid,
    floor_switch: Uuid,
    ceiling: Uuid,
    ceiling_switch: Uuid,
    front_door: Uuid,
    front_door_lock: Uuid,
}

pub(super) fn build(home: &Home) -> Vec<Scene> {
    let Some(targets) = SceneTargets::resolve(home) else {
        return Vec::new();
    };
    vec![
        good_morning(&targets),
        movie_night(&targets),
        away(&targets),
        good_night(&targets),
    ]
}

impl SceneTargets {
    fn resolve(home: &Home) -> Option<Self> {
        let (floor, floor_brightness) =
            find(home, "Lounge", "Floor Lamp", CapabilityKind::Brightness)?;
        let (_, floor_switch) = find(home, "Lounge", "Floor Lamp", CapabilityKind::Switch)?;
        let (ceiling, ceiling_switch) =
            find(home, "Lounge", "Ceiling Lights", CapabilityKind::Switch)?;
        let (front_door, front_door_lock) =
            find(home, "Lounge", "Front Door", CapabilityKind::Lock)?;
        Some(Self {
            floor,
            floor_brightness,
            floor_switch,
            ceiling,
            ceiling_switch,
            front_door,
            front_door_lock,
        })
    }
}

fn find(
    home: &Home,
    room_name: &str,
    device_name: &str,
    kind: CapabilityKind,
) -> Option<(Uuid, Uuid)> {
    let device = home
        .rooms
        .iter()
        .find(|room| room.name == room_name)?
        .devices
        .iter()
        .find(|device| device.name == device_name)?;
    let capability = device
        .capabilities
        .iter()
        .find(|capability| capability.kind == kind)?;
    Some((device.id, capability.id))
}

fn good_morning(targets: &SceneTargets) -> Scene {
    scene(
        "Good Morning",
        "sun",
        vec![
            action(
                targets.ceiling,
                targets.ceiling_switch,
                CapabilityValue::Boolean(true),
            ),
            action(
                targets.floor,
                targets.floor_brightness,
                CapabilityValue::Number(70.0),
            ),
            action(
                targets.floor,
                targets.floor_switch,
                CapabilityValue::Boolean(true),
            ),
        ],
    )
}

fn movie_night(targets: &SceneTargets) -> Scene {
    scene(
        "Movie Night",
        "film",
        vec![
            action(
                targets.ceiling,
                targets.ceiling_switch,
                CapabilityValue::Boolean(false),
            ),
            action(
                targets.floor,
                targets.floor_brightness,
                CapabilityValue::Number(20.0),
            ),
            action(
                targets.floor,
                targets.floor_switch,
                CapabilityValue::Boolean(true),
            ),
        ],
    )
}

fn away(targets: &SceneTargets) -> Scene {
    scene("Away", "house", lights_off_and_lock(targets))
}

fn good_night(targets: &SceneTargets) -> Scene {
    scene("Good Night", "moon", lights_off_and_lock(targets))
}

fn lights_off_and_lock(targets: &SceneTargets) -> Vec<SceneAction> {
    vec![
        action(
            targets.ceiling,
            targets.ceiling_switch,
            CapabilityValue::Boolean(false),
        ),
        action(
            targets.floor,
            targets.floor_brightness,
            CapabilityValue::Number(0.0),
        ),
        action(
            targets.floor,
            targets.floor_switch,
            CapabilityValue::Boolean(false),
        ),
        action(
            targets.front_door,
            targets.front_door_lock,
            CapabilityValue::Boolean(true),
        ),
    ]
}

fn scene(name: &str, icon: &str, actions: Vec<SceneAction>) -> Scene {
    Scene {
        id: Uuid::new_v4(),
        name: name.into(),
        icon: icon.into(),
        actions,
    }
}

fn action(device_id: Uuid, capability_id: Uuid, value: CapabilityValue) -> SceneAction {
    SceneAction {
        device_id,
        capability_id,
        value,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn builds_all_demo_scenes_from_the_seeded_home() {
        let (home, _, _) = super::super::seed();
        let scenes = build(&home);

        assert_eq!(scenes.len(), 4);
        assert!(scenes.iter().all(|scene| !scene.actions.is_empty()));
    }
}
