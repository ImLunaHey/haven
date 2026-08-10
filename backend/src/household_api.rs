use crate::household_runtime::transition_mode;
use crate::*;

pub(crate) async fn set_mode(
    State(s): State<AppState>,
    Json(command): Json<ModeCommand>,
) -> Result<Json<HouseholdContext>, StatusCode> {
    let minutes = command.duration_minutes.unwrap_or(match command.mode {
        HouseholdMode::Holiday => 10_080,
        _ => 120,
    });
    if !(1..=43_200).contains(&minutes) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let current = s.context.read().await.clone();
    transition_mode(
        &s,
        command.mode,
        "You set a temporary household mode.".into(),
        Some(Utc::now() + Duration::minutes(minutes)),
        current.occupied_rooms,
        current.people,
    )
    .await;
    Ok(Json(s.context.read().await.clone()))
}
pub(crate) async fn read_notification(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut items = s.notifications.write().await;
    let item = items
        .iter_mut()
        .find(|n| n.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    item.read = true;
    Ok(StatusCode::NO_CONTENT)
}

pub(crate) async fn notifications(State(s): State<AppState>) -> Json<Vec<Notification>> {
    Json(s.notifications.read().await.iter().cloned().collect())
}
pub(crate) async fn activity(State(s): State<AppState>) -> Json<Vec<ActivityEntry>> {
    Json(s.activity.read().await.iter().cloned().collect())
}
pub(crate) async fn context(State(s): State<AppState>) -> Json<HouseholdContext> {
    Json(s.context.read().await.clone())
}
pub(crate) async fn schedules(State(s): State<AppState>) -> Json<Vec<config::ScheduleConfig>> {
    Json(s.config.load().schedules.clone())
}
pub(crate) async fn calendar(State(s): State<AppState>) -> Json<Vec<CalendarEvent>> {
    let mut events = s.calendar.read().await.clone();
    events.sort_by_key(|event| event.start);
    Json(events)
}
pub(crate) async fn create_calendar_event(
    State(s): State<AppState>,
    Json(input): Json<CalendarEventInput>,
) -> Result<(StatusCode, Json<CalendarEvent>), StatusCode> {
    let event = calendar_event_from_input(Uuid::new_v4(), input)?;
    s.calendar.write().await.push(event.clone());
    let _ = s.tx.send(RealtimeEvent::CalendarChanged);
    Ok((StatusCode::CREATED, Json(event)))
}
pub(crate) async fn update_calendar_event(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<CalendarEventInput>,
) -> Result<Json<CalendarEvent>, StatusCode> {
    let next = calendar_event_from_input(id, input)?;
    let mut events = s.calendar.write().await;
    let event = events
        .iter_mut()
        .find(|event| event.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    *event = next.clone();
    drop(events);
    let _ = s.tx.send(RealtimeEvent::CalendarChanged);
    Ok(Json(next))
}
pub(crate) async fn delete_calendar_event(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut events = s.calendar.write().await;
    let before = events.len();
    events.retain(|event| event.id != id);
    if events.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(events);
    let _ = s.tx.send(RealtimeEvent::CalendarChanged);
    Ok(StatusCode::NO_CONTENT)
}
fn calendar_event_from_input(
    id: Uuid,
    input: CalendarEventInput,
) -> Result<CalendarEvent, StatusCode> {
    let title = valid_structure_name(&input.title)?;
    if input.end <= input.start
        || input
            .location
            .as_ref()
            .is_some_and(|value| value.len() > 200)
    {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    Ok(CalendarEvent {
        id,
        title: title.into(),
        start: input.start,
        end: input.end,
        all_day: input.all_day,
        location: input.location.filter(|value| !value.trim().is_empty()),
    })
}
pub(crate) async fn todos(State(s): State<AppState>) -> Json<Vec<TodoItem>> {
    Json(s.todos.read().await.clone())
}
pub(crate) async fn create_todo(
    State(s): State<AppState>,
    Json(input): Json<TodoInput>,
) -> Result<(StatusCode, Json<TodoItem>), StatusCode> {
    let todo = todo_from_input(Uuid::new_v4(), input)?;
    s.todos.write().await.push(todo.clone());
    let _ = s.tx.send(RealtimeEvent::TodosChanged);
    Ok((StatusCode::CREATED, Json(todo)))
}
pub(crate) async fn update_todo(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
    Json(input): Json<TodoInput>,
) -> Result<Json<TodoItem>, StatusCode> {
    let next = todo_from_input(id, input)?;
    let mut todos = s.todos.write().await;
    let todo = todos
        .iter_mut()
        .find(|todo| todo.id == id)
        .ok_or(StatusCode::NOT_FOUND)?;
    *todo = next.clone();
    drop(todos);
    let _ = s.tx.send(RealtimeEvent::TodosChanged);
    Ok(Json(next))
}
pub(crate) async fn delete_todo(
    State(s): State<AppState>,
    Path(id): Path<Uuid>,
) -> Result<StatusCode, StatusCode> {
    let mut todos = s.todos.write().await;
    let before = todos.len();
    todos.retain(|todo| todo.id != id);
    if todos.len() == before {
        return Err(StatusCode::NOT_FOUND);
    }
    drop(todos);
    let _ = s.tx.send(RealtimeEvent::TodosChanged);
    Ok(StatusCode::NO_CONTENT)
}
fn todo_from_input(id: Uuid, input: TodoInput) -> Result<TodoItem, StatusCode> {
    Ok(TodoItem {
        id,
        title: valid_structure_name(&input.title)?.into(),
        completed: input.completed,
        due: input.due,
    })
}
pub(crate) async fn conversation(
    State(s): State<AppState>,
    Json(input): Json<ConversationInput>,
) -> Result<Json<ConversationResponse>, StatusCode> {
    let text = input.text.trim();
    if text.is_empty() || text.len() > 500 {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let normalised = text.to_ascii_lowercase();
    if let Some(title) = normalised
        .strip_prefix("add ")
        .and_then(|value| value.strip_suffix(" to my todo list"))
        .or_else(|| normalised.strip_prefix("remember to "))
    {
        let title = title.trim();
        if title.is_empty() {
            return Err(StatusCode::UNPROCESSABLE_ENTITY);
        }
        let todo = TodoItem {
            id: Uuid::new_v4(),
            title: title.into(),
            completed: false,
            due: None,
        };
        s.todos.write().await.push(todo);
        let _ = s.tx.send(RealtimeEvent::TodosChanged);
        return Ok(Json(ConversationResponse {
            speech: format!("I added {title} to your to-do list."),
            action: Some("todo_created".into()),
        }));
    }
    if normalised.contains("what") && normalised.contains("temperature") {
        let home = s.home.read().await;
        if let Some((room, value, unit)) = home.rooms.iter().find_map(|room| {
            normalised
                .contains(&room.name.to_ascii_lowercase())
                .then(|| {
                    room.devices
                        .iter()
                        .flat_map(|device| &device.capabilities)
                        .find(|capability| matches!(capability.kind, CapabilityKind::Temperature))
                        .and_then(|capability| {
                            capability.value.number().map(|value| {
                                (
                                    room.name.clone(),
                                    value,
                                    capability.unit.clone().unwrap_or_else(|| "°C".into()),
                                )
                            })
                        })
                })
                .flatten()
        }) {
            return Ok(Json(ConversationResponse {
                speech: format!("{room} is {value:.1}{unit}."),
                action: Some("state_queried".into()),
            }));
        }
    }
    if normalised.contains("next calendar") || normalised.contains("next event") {
        let now = Utc::now();
        let event = s
            .calendar
            .read()
            .await
            .iter()
            .filter(|event| event.end >= now)
            .min_by_key(|event| event.start)
            .cloned();
        let speech = event.map_or_else(
            || "There are no upcoming calendar events.".into(),
            |event| {
                format!(
                    "Your next event is {} at {}.",
                    event.title,
                    event.start.format("%A at %H:%M")
                )
            },
        );
        return Ok(Json(ConversationResponse {
            speech,
            action: Some("calendar_queried".into()),
        }));
    }
    if let Some(scene) = s
        .scenes
        .read()
        .await
        .iter()
        .find(|scene| normalised.contains(&scene.name.to_ascii_lowercase()))
        .cloned()
    {
        activate_scene(State(s.clone()), Path(scene.id)).await?;
        return Ok(Json(ConversationResponse {
            speech: format!("I activated {}.", scene.name),
            action: Some("scene_activated".into()),
        }));
    }
    let desired = if normalised.starts_with("turn on ") {
        Some(true)
    } else if normalised.starts_with("turn off ") {
        Some(false)
    } else {
        None
    };
    if let Some(desired) = desired {
        let target = {
            let home = s.home.read().await;
            home.rooms
                .iter()
                .flat_map(|room| &room.devices)
                .find_map(|device| {
                    normalised
                        .contains(&device.name.to_ascii_lowercase())
                        .then(|| {
                            device
                                .capabilities
                                .iter()
                                .find(|capability| {
                                    capability.writable
                                        && matches!(capability.value, CapabilityValue::Boolean(_))
                                })
                                .map(|capability| (device.id, capability.id, device.name.clone()))
                        })
                        .flatten()
                })
        };
        if let Some((device_id, capability_id, name)) = target {
            command(
                State(s.clone()),
                Path((device_id, capability_id)),
                Json(Command {
                    value: CapabilityValue::Boolean(desired),
                }),
            )
            .await?;
            return Ok(Json(ConversationResponse {
                speech: format!("I turned {} {name}.", if desired { "on" } else { "off" }),
                action: Some("device_command".into()),
            }));
        }
    }
    Ok(Json(ConversationResponse {
        speech: "I couldn't match that to a home, scene, device, calendar, or to-do action yet."
            .into(),
        action: None,
    }))
}
pub(crate) async fn weather(
    State(s): State<AppState>,
    Query(query): Query<WeatherQuery>,
) -> Result<Json<WeatherForecast>, StatusCode> {
    let hours = query.hours.unwrap_or(48);
    if !(1..=168).contains(&hours) {
        return Err(StatusCode::UNPROCESSABLE_ENTITY);
    }
    let forecast = s
        .weather_forecast
        .read()
        .await
        .clone()
        .ok_or(StatusCode::SERVICE_UNAVAILABLE)?;
    Ok(Json(WeatherForecast {
        generated_at: forecast.generated_at,
        unit: forecast.unit,
        points: forecast.points.into_iter().take(hours).collect(),
    }))
}
