use crate::*;

pub(crate) async fn areas(State(s): State<AppState>) -> Json<Vec<Area>> {
    Json(s.home.read().await.areas.clone())
}
pub(crate) async fn create_area(
    State(s): State<AppState>,
    Json(input): Json<AreaInput>,
) -> Result<(StatusCode, Json<Area>), StatusCode> {
    let name = valid_structure_name(&input.name)?;
    let mut home = s.home.write().await;
    if home
        .areas
        .iter()
        .any(|area| area.name.eq_ignore_ascii_case(name))
    {
        return Err(StatusCode::CONFLICT);
    }
    let area = Area {
        id: Uuid::new_v4(),
        name: name.into(),
    };
    home.areas.push(area.clone());
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok((StatusCode::CREATED, Json(area)))
}
pub(crate) async fn update_area(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<AreaInput>,
) -> Result<Json<Area>, StatusCode> {
    let name = valid_structure_name(&input.name)?;
    let mut home = s.home.write().await;
    if home
        .areas
        .iter()
        .any(|area| area.id != id && area.name.eq_ignore_ascii_case(name))
    {
        return Err(StatusCode::CONFLICT);
    }
    let area = home
        .areas
        .iter_mut()
        .find(|area| area.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    area.name = name.into();
    let area = area.clone();
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(Json(area))
}
pub(crate) async fn delete_area(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut home = s.home.write().await;
    if home.rooms.iter().any(|room| room.area_id == Some(id)) {
        return Err(StatusCode::CONFLICT);
    }
    let before = home.areas.len();
    home.areas.retain(|area| area.id != id);
    if home.areas.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(StatusCode::NO_CONTENT)
}
pub(crate) fn valid_structure_name(value: &str) -> Result<&str, StatusCode> {
    let value = value.trim();
    if value.is_empty() || value.len() > 80 {
        Err(StatusCode::UNPROCESSABLE_ENTITY)
    } else {
        Ok(value)
    }
}
pub(crate) async fn rooms(State(s): State<AppState>) -> Json<Vec<Room>> {
    Json(s.home.read().await.rooms.clone())
}
pub(crate) async fn update_room(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<RoomInput>,
) -> Result<Json<Room>, StatusCode> {
    let name = valid_structure_name(&input.name)?;
    let mut home = s.home.write().await;
    if input
        .area_id
        .is_some_and(|id| !home.areas.iter().any(|area| area.id == id))
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    if home
        .rooms
        .iter()
        .any(|room| room.id != id && room.name.eq_ignore_ascii_case(name))
    {
        return Err(StatusCode::CONFLICT);
    }
    let room = home
        .rooms
        .iter_mut()
        .find(|room| room.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    room.name = name.into();
    room.area_id = input.area_id;
    for device in &mut room.devices {
        device.room_id = Some(room.id);
    }
    let room = room.clone();
    drop(home);
    let _ = s.tx.send(RealtimeEvent::HomeStructureChanged);
    Ok(Json(room))
}
pub(crate) async fn room(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<Json<Room>, StatusCode> {
    s.home
        .read()
        .await
        .rooms
        .iter()
        .find(|r| r.id == id)
        .cloned()
        .map(Json)
        .ok_or(StatusCode::NOT_FOUND)
}
