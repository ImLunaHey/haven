use super::{Device, Home};
use uuid::Uuid;

impl Home {
    pub(crate) fn devices(&self) -> impl Iterator<Item = &Device> {
        self.services
            .iter()
            .chain(self.rooms.iter().flat_map(|room| &room.devices))
    }

    pub(crate) fn devices_mut(&mut self) -> impl Iterator<Item = &mut Device> {
        self.services
            .iter_mut()
            .chain(self.rooms.iter_mut().flat_map(|room| &mut room.devices))
    }

    pub(crate) fn device(&self, id: Uuid) -> Option<&Device> {
        self.devices().find(|device| device.id == id)
    }

    pub(crate) fn device_location_name(&self, device: &Device) -> Option<&str> {
        let room_id = device.room_id?;
        self.rooms
            .iter()
            .find(|room| room.id == room_id)
            .map(|room| room.name.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seed;

    #[test]
    fn home_device_iteration_includes_services_without_a_room() {
        let mut home = seed::seed().0;
        let mut service = home.rooms[0].devices[0].clone();
        service.id = Uuid::new_v4();
        service.room_id = None;
        home.services.push(service.clone());

        assert_eq!(
            home.device(service.id).map(|device| device.room_id),
            Some(None)
        );
        assert_eq!(home.device_location_name(&service), None);
        assert_eq!(
            home.devices()
                .filter(|device| device.id == service.id)
                .count(),
            1
        );
    }
}
