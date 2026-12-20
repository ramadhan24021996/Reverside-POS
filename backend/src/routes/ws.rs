use crate::auth::load_auth_user_by_token;
use crate::error::{AppError, AppResult};
use crate::AppState;
use axum::{
    extract::{Query, State},
    response::sse::{Event, KeepAlive, Sse},
    routing::get,
    Router,
};
use futures::stream::Stream;
use serde::Deserialize;
use std::convert::Infallible;
use tokio_stream::{wrappers::BroadcastStream, StreamExt};

pub fn router() -> Router<AppState> {
    Router::new().route("/events/stream", get(event_stream))
}

#[derive(Deserialize)]
pub struct StreamQuery {
    pub token: Option<String>,
}

async fn event_stream(
    State(state): State<AppState>,
    Query(q): Query<StreamQuery>,
) -> AppResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    let token = q
        .token
        .ok_or_else(|| AppError::unauthorized("Token diperlukan untuk stream realtime"))?;
    let user = load_auth_user_by_token(&state.pool, &token).await?;
    let rx = state.realtime.subscribe();

    let stream = BroadcastStream::new(rx).filter_map(move |item| match item {
        Ok(ev) => {
            if let Some(ref req_perm) = ev.required_permission {
                if !user.has_permission(req_perm) {
                    return None;
                }
            }
            let data = serde_json::to_string(&ev).unwrap_or_else(|_| "{}".to_string());
            Some(Ok(Event::default().id(ev.id.to_string()).event("pos").data(data)))
        }
        Err(_) => None,
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}
