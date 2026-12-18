//! Inbound message plumbing: drop redelivered envelopes and keep replies in order.
//!
//! The receive loop used to spawn one task per message, so two messages sent close
//! together in a group could be answered out of order (whichever translation finished
//! first was posted first). [`KeyedSerialQueue`] runs messages that share a key (the
//! group, or the sender for DMs) one at a time in arrival order, while different keys
//! still run in parallel.
//!
//! Signal can deliver the same message twice; [`RecentMessages`] remembers recent
//! `(source, timestamp)` pairs so a redelivery is not answered twice.

use signal_client::BotMessage;
use std::collections::{HashMap, HashSet, VecDeque};
use std::future::Future;
use std::pin::Pin;
use std::sync::{Arc, Mutex};
use std::time::Duration;
use tokio::sync::mpsc;

/// How many recent message ids [`RecentMessages`] remembers.
pub const RECENT_MESSAGE_CAPACITY: usize = 2048;

/// How long an idle per-key worker waits for more messages before exiting.
pub const QUEUE_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// Ordering key: the group for group messages, otherwise the sender.
pub fn order_key(message: &BotMessage) -> String {
    match &message.group_id {
        Some(gid) => format!("group:{gid}"),
        None => format!("dm:{}", message.source),
    }
}

/// Bounded memory of recently seen messages, for dropping redeliveries.
pub struct RecentMessages {
    capacity: usize,
    seen: HashSet<(String, String, i64)>,
    order: VecDeque<(String, String, i64)>,
}

impl RecentMessages {
    pub fn new(capacity: usize) -> Self {
        Self {
            capacity: capacity.max(1),
            seen: HashSet::new(),
            order: VecDeque::new(),
        }
    }

    /// Record the message; returns false when it was already seen (a redelivery).
    ///
    /// Messages without a sender timestamp are always treated as new.
    pub fn first_sighting(&mut self, message: &BotMessage) -> bool {
        if message.message_timestamp == 0 {
            return true;
        }
        let id = (
            order_key(message),
            message.source.clone(),
            message.message_timestamp,
        );
        if self.seen.contains(&id) {
            return false;
        }
        if self.order.len() >= self.capacity {
            if let Some(oldest) = self.order.pop_front() {
                self.seen.remove(&oldest);
            }
        }
        self.seen.insert(id.clone());
        self.order.push_back(id);
        true
    }
}

type BoxFuture = Pin<Box<dyn Future<Output = ()> + Send>>;
type Handler<T> = Arc<dyn Fn(T) -> BoxFuture + Send + Sync>;

/// Runs items with the same key one at a time, in submit order; keys run in parallel.
pub struct KeyedSerialQueue<T: Send + 'static> {
    handler: Handler<T>,
    idle_timeout: Duration,
    workers: Arc<Mutex<HashMap<String, mpsc::UnboundedSender<T>>>>,
}

impl<T: Send + 'static> KeyedSerialQueue<T> {
    pub fn new<F, Fut>(idle_timeout: Duration, handler: F) -> Self
    where
        F: Fn(T) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        Self {
            handler: Arc::new(move |item| Box::pin(handler(item))),
            idle_timeout,
            workers: Arc::new(Mutex::new(HashMap::new())),
        }
    }

    /// Queue `item` behind earlier items with the same key. Must run inside a Tokio runtime.
    pub fn submit(&self, key: String, item: T) {
        let mut workers = self.workers.lock().unwrap();
        let item = match workers.get(&key) {
            Some(tx) => match tx.send(item) {
                Ok(()) => return,
                Err(mpsc::error::SendError(item)) => item,
            },
            None => item,
        };
        let (tx, rx) = mpsc::unbounded_channel();
        // Fresh channel with its receiver alive: this send cannot fail.
        let _ = tx.send(item);
        workers.insert(key.clone(), tx);
        drop(workers);
        tokio::spawn(run_worker(
            key,
            rx,
            Arc::clone(&self.handler),
            Arc::clone(&self.workers),
            self.idle_timeout,
        ));
    }

    /// Number of keys with a live worker (for tests and diagnostics).
    pub fn active_keys(&self) -> usize {
        self.workers.lock().unwrap().len()
    }
}

async fn run_worker<T: Send + 'static>(
    key: String,
    mut rx: mpsc::UnboundedReceiver<T>,
    handler: Handler<T>,
    workers: Arc<Mutex<HashMap<String, mpsc::UnboundedSender<T>>>>,
    idle_timeout: Duration,
) {
    loop {
        match tokio::time::timeout(idle_timeout, rx.recv()).await {
            Ok(Some(item)) => handler(item).await,
            Ok(None) => return,
            Err(_) => {
                // Submits happen under this lock, so an empty queue here stays empty.
                let mut map = workers.lock().unwrap();
                if rx.is_empty() {
                    map.remove(&key);
                    return;
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn msg(group: Option<&str>, source: &str, ts: i64) -> BotMessage {
        BotMessage {
            source: source.into(),
            source_number: None,
            source_name: None,
            text: "hi".into(),
            timestamp: ts,
            message_timestamp: ts,
            is_group: group.is_some(),
            group_id: group.map(str::to_string),
            group_name: None,
            receiving_account: "bot".into(),
            attachments: vec![],
            quote: None,
        }
    }

    #[test]
    fn order_key_uses_group_then_sender() {
        assert_eq!(order_key(&msg(Some("g1"), "u1", 1)), "group:g1");
        assert_eq!(order_key(&msg(None, "u1", 1)), "dm:u1");
    }

    #[test]
    fn redelivery_is_dropped() {
        let mut recent = RecentMessages::new(8);
        let m = msg(Some("g1"), "josh", 100);
        assert!(recent.first_sighting(&m));
        assert!(!recent.first_sighting(&m.clone()));
        assert!(recent.first_sighting(&msg(Some("g1"), "josh", 101)));
        assert!(recent.first_sighting(&msg(Some("g1"), "amy", 100)));
        assert!(recent.first_sighting(&msg(Some("g2"), "josh", 100)));
    }

    #[test]
    fn zero_timestamp_is_never_deduped() {
        let mut recent = RecentMessages::new(8);
        let m = msg(None, "josh", 0);
        assert!(recent.first_sighting(&m));
        assert!(recent.first_sighting(&m));
    }

    #[test]
    fn oldest_entry_is_evicted_at_capacity() {
        let mut recent = RecentMessages::new(2);
        let a = msg(None, "a", 1);
        assert!(recent.first_sighting(&a));
        assert!(recent.first_sighting(&msg(None, "b", 2)));
        assert!(recent.first_sighting(&msg(None, "c", 3)));
        // `a` was evicted, so it reads as new again.
        assert!(recent.first_sighting(&a));
        assert!(!recent.first_sighting(&msg(None, "c", 3)));
    }

    #[tokio::test]
    async fn same_key_runs_in_submit_order_even_when_first_is_slow() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        let queue = KeyedSerialQueue::new(Duration::from_secs(5), move |(n, delay): (u32, u64)| {
            let log = Arc::clone(&log2);
            async move {
                tokio::time::sleep(Duration::from_millis(delay)).await;
                log.lock().unwrap().push(n);
            }
        });
        queue.submit("g".into(), (1, 80));
        queue.submit("g".into(), (2, 0));
        queue.submit("g".into(), (3, 10));
        tokio::time::sleep(Duration::from_millis(250)).await;
        assert_eq!(*log.lock().unwrap(), vec![1, 2, 3]);
    }

    #[tokio::test]
    async fn different_keys_run_in_parallel() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        let queue = KeyedSerialQueue::new(
            Duration::from_secs(5),
            move |(key, delay): (&'static str, u64)| {
                let log = Arc::clone(&log2);
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    log.lock().unwrap().push(key);
                }
            },
        );
        queue.submit("slow".into(), ("slow", 150));
        queue.submit("fast".into(), ("fast", 0));
        tokio::time::sleep(Duration::from_millis(300)).await;
        assert_eq!(*log.lock().unwrap(), vec!["fast", "slow"]);
    }

    #[tokio::test]
    async fn idle_worker_exits_and_key_restarts() {
        let count = Arc::new(Mutex::new(0u32));
        let count2 = Arc::clone(&count);
        let queue = KeyedSerialQueue::new(Duration::from_millis(30), move |_: ()| {
            let count = Arc::clone(&count2);
            async move {
                *count.lock().unwrap() += 1;
            }
        });
        queue.submit("g".into(), ());
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert_eq!(queue.active_keys(), 1);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(queue.active_keys(), 0);
        queue.submit("g".into(), ());
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert_eq!(*count.lock().unwrap(), 2);
    }
}
