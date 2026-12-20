use chrono::{DateTime, Utc};
use serde::Serialize;
use serde_json::Value;
use tokio::sync::broadcast;
use uuid::Uuid;

#[derive(Clone, Debug, Serialize)]
pub struct RealtimeEvent {
    pub id: Uuid,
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
