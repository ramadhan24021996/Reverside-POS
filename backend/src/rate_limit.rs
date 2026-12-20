use std::collections::{HashMap, VecDeque};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

#[derive(Clone)]
pub struct RateLimiter {
    max_requests: usize,
    window: Duration,
    buckets: Arc<Mutex<HashMap<String, VecDeque<Instant>>>>,
}

impl RateLimiter {
    pub fn new(max_requests: usize, window_secs: u64) -> Self {
        Self {
            max_requests: max_requests.max(1),
            window: Duration::from_secs(window_secs.max(1)),
            buckets: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Check if `key` is allowed under the sliding window.
    /// Returns `Ok(())` if allowed, or `Err(retry_after_secs)` if rate limited.
    pub fn check(&self, key: &str) -> Result<(), u64> {
        let now = Instant::now();
        let cutoff = now.checked_sub(self.window).unwrap_or(now);

        let mut map = self.buckets.lock().unwrap_or_else(|e| e.into_inner());

        // Opportunistic pruning to prevent unbounded memory growth
        if map.len() > 2048 {
            map.retain(|_, q| {
                while q.front().is_some_and(|t| *t < cutoff) {
                    q.pop_front();
                }
                !q.is_empty()
            });
        }

        let queue = map.entry(key.to_string()).or_default();
        while queue.front().is_some_and(|t| *t < cutoff) {
            queue.pop_front();
        }

        if queue.len() >= self.max_requests {
            let oldest = *queue.front().unwrap_or(&now);
            let elapsed = now.saturating_duration_since(oldest);
            let retry_after = self.window.saturating_sub(elapsed).as_secs().max(1);
            return Err(retry_after);
        }

        queue.push_back(now);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rate_limiter_enforces_limit_and_isolates_keys() {
        let rl = RateLimiter::new(2, 60);
        assert!(rl.check("user-a").is_ok());
        assert!(rl.check("user-a").is_ok());
        assert!(rl.check("user-a").is_err());
        // Different key stays unaffected (prevents cross-user DoS)
        assert!(rl.check("user-b").is_ok());
    }
}
