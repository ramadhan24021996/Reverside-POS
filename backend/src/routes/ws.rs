use crate::auth::{extract_cookie_token, load_auth_user_by_token, AuthUser};
use crate::error::{AppError, AppResult};
use crate::routes::auth::SSE_COOKIE_NAME;
use crate::AppState;
use axum::{
    extract::{Query, State},
    http::HeaderMap,
    response::sse::{Event, KeepAlive, Sse},
    routing::{get, post},
    Json, Router,
};
use futures::stream::Stream;
use serde::Deserialize;
use serde_json::{json, Value};
use std::convert::Infallible;
use tokio_stream::{wrappers::BroadcastStream, StreamExt};

pub fn router() -> Router<AppState> {
    Router::new()
        .route("/events/ticket", post(issue_sse_ticket))
        .route("/events/stream", get(event_stream))
}

#[derive(Deserialize)]
pub struct StreamQuery {
    pub ticket: Option<String>,
    pub token: Option<String>,
}

/// Issue a short-lived (30s) single-use SSE ticket using Bearer authentication.
/// Prevents long-lived session tokens from appearing in URL query strings (FINDING-002).
async fn issue_sse_ticket(
    State(state): State<AppState>,
    auth: AuthUser,
) -> AppResult<Json<Value>> {
    let key = format!("sse:{}:{}", auth.outlet_id, auth.user_id);
    if let Err(retry) = state.sse_ticket_limiter.check(&key) {
        return Err(AppError::too_many_requests(
            format!("Terlalu banyak permintaan tiket SSE. Coba lagi dalam {retry} detik."),
            retry,
        ));
    }
    let ticket = state.sse_tickets.issue(auth);
    Ok(Json(json!({
        "ticket": ticket,
        "expires_in_secs": 30,
    })))
}

async fn event_stream(
    State(state): State<AppState>,
    headers: HeaderMap,
    Query(q): Query<StreamQuery>,
) -> AppResult<Sse<impl Stream<Item = Result<Event, Infallible>>>> {
    // Reject cross-origin EventSource attempts when Origin header is present and untrusted
    if let Some(origin) = headers.get(axum::http::header::ORIGIN).and_then(|v| v.to_str().ok()) {
        if !state.config.cors_allowed_origins.iter().any(|o| o == origin) {
            return Err(AppError::forbidden("Origin tidak diizinkan untuk stream SSE"));
        }
    }

    // Priority: 1) HttpOnly cookie, 2) single-use ticket, 3) legacy query token (disabled by default)
    let user = if let Some(cookie_tok) = extract_cookie_token(&headers, SSE_COOKIE_NAME) {
        load_auth_user_by_token(&state.pool, &cookie_tok).await?
    } else if let Some(ref ticket) = q.ticket {
        state
            .sse_tickets
            .consume(ticket)
            .ok_or_else(|| AppError::unauthorized("Ticket SSE tidak valid atau sudah kedaluwarsa"))?
    } else if state.config.allow_legacy_sse_query_token {
        let token = q
            .token
            .ok_or_else(|| AppError::unauthorized("Autentikasi diperlukan untuk stream realtime"))?;
        load_auth_user_by_token(&state.pool, &token).await?
    } else {
        return Err(AppError::unauthorized(
            "Gunakan cookie HttpOnly atau POST /api/v1/events/ticket untuk stream realtime",
        ));
    };

    let rx = state.realtime.subscribe();

    let stream = BroadcastStream::new(rx).filter_map(move |item| match item {
        Ok(ev) => {
            if let Some(ev_outlet) = ev.outlet_id {
                if ev_outlet != user.outlet_id {
                    return None;
                }
            }
            if let Some(ref req_perm) = ev.required_permission {
                if !user.has_permission(req_perm) {
                    return None;
                }
            }
            let data = serde_json::to_string(&ev).unwrap_or_else(|_| "{}".to_string());
            Some(Ok(Event::default().id(ev.id.to_string()).event("pos").data(data)))
        }
        Err(_) => Some(Ok(
            Event::default()
                .event("pos")
                .data(r#"{"id":"resync","event_type":"RESYNC","payload":null,"timestamp":""}"#),
        )),
    });

    Ok(Sse::new(stream).keep_alive(KeepAlive::default()))
}
