use crate::auth::{generate_session_token, hash_token, AuthUser};
use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
pub struct RealtimeEvent {
    pub id: Uuid,
    #[serde(skip_serializing)]
    pub outlet_id: Option<Uuid>,
    pub event_type: String,
    pub required_permission: Option<String>,
    pub payload: Value,
    pub timestamp: DateTime<Utc>,
}

#[derive(Clone)]
pub struct RealtimeHub {
    sender: broadcast::Sender<RealtimeEvent>,
}

impl RealtimeHub {
    pub fn new() -> Self {
        let (sender, _) = broadcast::channel(512);
        Self { sender }
    }

    pub fn publish(
        &self,
        event_type: impl Into<String>,
        required_permission: Option<&str>,
        payload: Value,
    ) {
        let event = RealtimeEvent {
            id: Uuid::new_v4(),
            outlet_id: None,
            event_type: event_type.into(),
            required_permission: required_permission.map(|s| s.to_string()),
            payload,
            timestamp: Utc::now(),
        };
        let _ = self.sender.send(event);
    }

    pub fn publish_for_outlet(
        &self,
        outlet_id: Uuid,
        event_type: impl Into<String>,
        required_permission: Option<&str>,
        payload: Value,
    ) {
        let event = RealtimeEvent {
            id: Uuid::new_v4(),
            outlet_id: Some(outlet_id),
            event_type: event_type.into(),
            required_permission: required_permission.map(|s| s.to_string()),
            payload,
            timestamp: Utc::now(),
        };
        let _ = self.sender.send(event);
    }

    pub fn subscribe(&self) -> broadcast::Receiver<RealtimeEvent> {
        self.sender.subscribe()
    }
}

impl Default for RealtimeHub {
    fn default() -> Self {
        Self::new()
    }
}

struct TicketEntry {
    user: AuthUser,
    expires_at: Instant,
}

/// One-time short-lived SSE ticket store (mitigates FINDING-002: avoids putting long-lived
/// session tokens in URL query strings, logs, or browser history).
#[derive(Clone)]
pub struct SseTicketStore {
    ttl: Duration,
    tickets: Arc<Mutex<HashMap<String, TicketEntry>>>,
}

impl SseTicketStore {
    pub fn new(ttl_secs: u64) -> Self {
        Self {
            ttl: Duration::from_secs(ttl_secs.max(5)),
            tickets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Issue a one-time random ticket, storing only its SHA-256 hash.
    pub fn issue(&self, user: AuthUser) -> String {
        let raw = generate_session_token();
        let hash = hash_token(&raw);
        let now = Instant::now();
        let mut map = self.tickets.lock().unwrap_or_else(|e| e.into_inner());
        map.retain(|_, e| e.expires_at > now);
        map.insert(
            hash,
            TicketEntry {
                user,
                expires_at: now + self.ttl,
            },
        );
        raw
    }

    /// Consume a ticket strictly once; returns `None` if invalid, expired, or already used.
    pub fn consume(&self, raw_ticket: &str) -> Option<AuthUser> {
        let hash = hash_token(raw_ticket);
        let now = Instant::now();
        let mut map = self.tickets.lock().unwrap_or_else(|e| e.into_inner());
        let entry = map.remove(&hash)?;
        if entry.expires_at > now {
            Some(entry.user)
        } else {
            None
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashSet;

    fn dummy_user() -> AuthUser {
        AuthUser {
            user_id: Uuid::new_v4(),
            outlet_id: Uuid::new_v4(),
            username: "tester".to_string(),
            full_name: "Tester".to_string(),
            roles: vec!["CASHIER".to_string()],
            permissions: HashSet::new(),
            session_id: Uuid::new_v4(),
        }
    }

    #[test]
    fn test_sse_ticket_is_single_use() {
        let store = SseTicketStore::new(30);
        let ticket = store.issue(dummy_user());
        assert!(store.consume(&ticket).is_some());
        // Replay must fail!
        assert!(store.consume(&ticket).is_none());
    }
}
