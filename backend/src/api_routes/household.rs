use crate::{
    AppState,
    household_api::{
        activity, calendar, context, conversation, create_calendar_event, create_todo,
        delete_calendar_event, delete_todo, notifications, read_notification, schedules, set_mode,
        todos, update_calendar_event, update_todo, weather,
    },
    notification_destinations_api::{
        delete_destination, destinations, test_destination, upsert_destination,
    },
    notification_policy_api::{policy, update_policy},
};
use axum::{
    Router,
    routing::{get, post, put},
};

pub(crate) fn routes() -> Router<AppState> {
    Router::new()
        .route("/api/notifications", get(notifications))
        .route("/api/notifications/destinations", get(destinations))
        .route("/api/notifications/policy", get(policy).put(update_policy))
        .route(
            "/api/notifications/destinations/{id}",
            put(upsert_destination).delete(delete_destination),
        )
        .route(
            "/api/notifications/destinations/{id}/test",
            post(test_destination),
        )
        .route("/api/notifications/{id}/read", put(read_notification))
        .route("/api/activity", get(activity))
        .route("/api/context", get(context))
        .route("/api/context/mode", post(set_mode))
        .route("/api/calendar", get(calendar).post(create_calendar_event))
        .route(
            "/api/calendar/{id}",
            put(update_calendar_event).delete(delete_calendar_event),
        )
        .route("/api/todos", get(todos).post(create_todo))
        .route("/api/todos/{id}", put(update_todo).delete(delete_todo))
        .route("/api/conversation", post(conversation))
        .route("/api/weather", get(weather))
        .route("/api/schedules", get(schedules))
}
