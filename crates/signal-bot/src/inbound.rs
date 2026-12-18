//! Inbound message plumbing: drop redelivered envelopes and keep replies in order.
//!
//! The receive loop used to spawn one task per message, so two messages sent close
//! together in a group could be answered out of order (whichever translation finished
//! first was posted first). [`KeyedSerialQueue`] runs messages that share a key (the
//! group, or the sender for DMs) one at a time in arrival order, while different keys
//! still run in parallel.
//!
//! Voice work waits on Whisper for up to minutes, so [`needs_ordering`] keeps it off the
//! queue. Each queued item also runs in its own task: a panic loses only that message,
//! and an item slower than the queue's `max_wait` keeps running while the queue moves on.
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
use tracing::{error, warn};

/// How many recent message ids [`RecentMessages`] remembers.
pub const RECENT_MESSAGE_CAPACITY: usize = 2048;

/// How long an idle per-key worker waits for more messages before exiting.
pub const QUEUE_IDLE_TIMEOUT: Duration = Duration::from_secs(60);

/// How long the queue waits for one item before moving on (the item keeps running).
pub const QUEUE_MAX_WAIT: Duration = Duration::from_secs(15);

/// Whether a message goes through the ordered queue.
///
/// Only plain group text needs its reply in order. Voice notes wait on Whisper for up
/// to minutes, and `!` commands (including transcribe on a quoted voice note) must not
/// sit behind a backlog: `!translate-all-off` has to work while NEAR is slow.
pub fn needs_ordering(message: &BotMessage) -> bool {
    !message.is_voice_note() && !message.text.trim_start().starts_with('!')
}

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
    max_wait: Duration,
    workers: Arc<Mutex<HashMap<String, mpsc::UnboundedSender<T>>>>,
}

impl<T: Send + 'static> KeyedSerialQueue<T> {
    /// `idle_timeout`: an idle key's worker exits after this. `max_wait`: the longest
    /// the queue waits for one item before starting the next (the slow one keeps running).
    pub fn new<F, Fut>(idle_timeout: Duration, max_wait: Duration, handler: F) -> Self
    where
        F: Fn(T) -> Fut + Send + Sync + 'static,
        Fut: Future<Output = ()> + Send + 'static,
    {
        Self {
            handler: Arc::new(move |item| Box::pin(handler(item))),
            idle_timeout,
            max_wait,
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
            self.max_wait,
        ));
    }

    /// Run `item` right away in its own task, outside any key's order.
    pub fn run_now(&self, item: T) {
        tokio::spawn((self.handler)(item));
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
    max_wait: Duration,
) {
    loop {
        match tokio::time::timeout(idle_timeout, rx.recv()).await {
            Ok(Some(item)) => {
                // Own task: a panic ends only this item, not the worker and its queue.
                let mut task = tokio::spawn(handler(item));
                match tokio::time::timeout(max_wait, &mut task).await {
                    Ok(Ok(())) => {}
                    Ok(Err(e)) => error!(key = %key, error = %e, "Queued message handler failed"),
                    Err(_) => warn!(
                        key = %key,
                        "Queued message still running after {max_wait:?}; starting the next one"
                    ),
                }
            }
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
        let queue = KeyedSerialQueue::new(
            Duration::from_secs(5),
            Duration::from_secs(5),
            move |(n, delay): (u32, u64)| {
                let log = Arc::clone(&log2);
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    log.lock().unwrap().push(n);
                }
            },
        );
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
        let queue = KeyedSerialQueue::new(
            Duration::from_millis(30),
            Duration::from_secs(5),
            move |_: ()| {
                let count = Arc::clone(&count2);
                async move {
                    *count.lock().unwrap() += 1;
                }
            },
        );
        queue.submit("g".into(), ());
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert_eq!(queue.active_keys(), 1);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(queue.active_keys(), 0);
        queue.submit("g".into(), ());
        tokio::time::sleep(Duration::from_millis(10)).await;
        assert_eq!(*count.lock().unwrap(), 2);
    }

    #[test]
    fn only_plain_text_is_queued() {
        use signal_client::{Attachment, QuotedMessage};
        let audio: Attachment = serde_json::from_value(serde_json::json!({
            "id": "a1",
            "contentType": "audio/aac",
            "size": 10
        }))
        .unwrap();

        let text = msg(Some("g"), "josh", 1);
        assert!(needs_ordering(&text));

        let mut voice = text.clone();
        voice.attachments = vec![audio.clone()];
        assert!(!needs_ordering(&voice));

        let quoted_voice = Some(QuotedMessage {
            id: 1,
            author_number: None,
            text: None,
            audio_attachment: Some(audio),
        });
        let mut transcribe = text.clone();
        transcribe.text = "!transcribe".into();
        transcribe.quote = quoted_voice.clone();
        assert!(!needs_ordering(&transcribe));

        // A plain reply to a voice note is ordinary text: keep it in order.
        let mut reply_to_voice = text.clone();
        reply_to_voice.text = "haha yes".into();
        reply_to_voice.quote = quoted_voice;
        assert!(needs_ordering(&reply_to_voice));

        // Commands never wait behind a backlog.
        let mut off = text;
        off.text = " !translate-all-off".into();
        assert!(!needs_ordering(&off));
    }

    #[tokio::test]
    async fn run_now_skips_a_busy_key() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        let queue = KeyedSerialQueue::new(
            Duration::from_secs(5),
            Duration::from_secs(5),
            move |(n, delay): (u32, u64)| {
                let log = Arc::clone(&log2);
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    log.lock().unwrap().push(n);
                }
            },
        );
        queue.submit("g".into(), (1, 150));
        queue.run_now((2, 0));
        tokio::time::sleep(Duration::from_millis(50)).await;
        assert_eq!(*log.lock().unwrap(), vec![2]);
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(*log.lock().unwrap(), vec![2, 1]);
    }

    #[tokio::test]
    async fn panic_loses_only_that_item() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        let queue = KeyedSerialQueue::new(
            Duration::from_secs(5),
            Duration::from_secs(5),
            move |n: u32| {
                let log = Arc::clone(&log2);
                async move {
                    if n == 1 {
                        panic!("handler bug");
                    }
                    log.lock().unwrap().push(n);
                }
            },
        );
        queue.submit("g".into(), 1);
        queue.submit("g".into(), 2);
        queue.submit("g".into(), 3);
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(*log.lock().unwrap(), vec![2, 3]);
    }

    #[tokio::test]
    async fn slow_item_does_not_hold_the_queue_past_max_wait() {
        let log = Arc::new(Mutex::new(Vec::new()));
        let log2 = Arc::clone(&log);
        let queue = KeyedSerialQueue::new(
            Duration::from_secs(5),
            Duration::from_millis(30),
            move |(n, delay): (u32, u64)| {
                let log = Arc::clone(&log2);
                async move {
                    tokio::time::sleep(Duration::from_millis(delay)).await;
                    log.lock().unwrap().push(n);
                }
            },
        );
        queue.submit("g".into(), (1, 200));
        queue.submit("g".into(), (2, 0));
        tokio::time::sleep(Duration::from_millis(100)).await;
        assert_eq!(
            *log.lock().unwrap(),
            vec![2],
            "second ran while the first was slow"
        );
        tokio::time::sleep(Duration::from_millis(200)).await;
        assert_eq!(*log.lock().unwrap(), vec![2, 1], "slow item still finished");
    }
}
