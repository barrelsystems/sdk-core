use super::{Error, BATCH_PATH, MAX_BATCH_BYTES};
use serde::{Deserialize, Serialize};
use std::{
    cell::Cell,
    sync::{
        atomic::{AtomicBool, AtomicU64, Ordering},
        mpsc, Arc,
    },
    time::Duration,
};

/// Cumulative delivery counters for a [`Client`]'s background worker, since it was opened.
#[derive(Debug, Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Status {
    pub delivered: u64,
    pub failed: u64,
    pub dropped: u64,
}

/// The outcome of one enqueued batch's delivery attempt, taken from [`Client::take_result`].
#[derive(Debug)]
pub struct DeliveryResult {
    pub batch_id: String,
    pub accepted: bool,
    pub error: Option<Error>,
}

/// Explicit flush coverage: completed attempts and the count still awaiting completion.
#[derive(Debug)]
pub struct FlushResult {
    pub outcomes: Vec<DeliveryResult>,
    pub pending: usize,
}

#[derive(Debug, Default)]
struct Counters {
    delivered: AtomicU64,
    failed: AtomicU64,
    dropped: AtomicU64,
}

/// A handle to the background worker that delivers batches to the local loopback receiver.
#[derive(Debug)]
pub struct Client {
    sender: mpsc::SyncSender<(String, String)>,
    results: mpsc::Receiver<DeliveryResult>,
    allowed: Arc<AtomicBool>,
    counters: Arc<Counters>,
    outstanding: Cell<usize>,
}

impl Client {
    /// Opens a client that always admits delivery; equivalent to [`Client::with_admission`] with `|| true`.
    pub fn open(port: u16) -> Result<Self, Error> {
        Self::with_admission(port, || true)
    }

    /// Opens a client whose background worker checks `admission` before every delivery attempt.
    pub fn with_admission(
        port: u16,
        admission: impl Fn() -> bool + Send + 'static,
    ) -> Result<Self, Error> {
        let agent = ureq::Agent::config_builder()
            .proxy(None)
            .max_redirects(0)
            .timeout_global(Some(Duration::from_millis(750)))
            .build()
            .new_agent();

        let (sender, requests) = mpsc::sync_channel::<(String, String)>(4);
        let (finished, results) = mpsc::sync_channel(4);
        let counters = Arc::new(Counters::default());
        let worker_counters = counters.clone();
        let allowed = Arc::new(AtomicBool::new(true));
        let worker_allowed = allowed.clone();

        std::thread::Builder::new()
            .name("barrel-local".into())
            .spawn(move || {
                while let Ok((batch_id, body)) = requests.recv() {
                    let permitted = || worker_allowed.load(Ordering::Acquire) && admission();
                    let outcome = if permitted() {
                        send(&agent, port, &batch_id, &body, &permitted)
                    } else {
                        Err(Error::Paused)
                    };

                    let accepted = outcome.is_ok();
                    let error = outcome.err();
                    let counter = if accepted {
                        &worker_counters.delivered
                    } else {
                        &worker_counters.failed
                    };

                    let _ = counter.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                        Some(n.saturating_add(1))
                    });
                    // Admission reserves one completion slot until the caller consumes it.
                    if finished
                        .send(DeliveryResult {
                            batch_id,
                            accepted,
                            error,
                        })
                        .is_err()
                    {
                        break;
                    }
                }
            })?;

        Ok(Self {
            sender,
            results,
            allowed,
            counters,
            outstanding: Cell::new(0),
        })
    }

    /// Admits at most four unresolved batches; returns `false` without blocking when full or oversized.
    pub fn enqueue(&self, batch_id: String, body: String) -> bool {
        let outstanding = self.outstanding.get();
        if body.len() > MAX_BATCH_BYTES
            || outstanding == 4
            || self.sender.try_send((batch_id, body)).is_err()
        {
            let _ = self
                .counters
                .dropped
                .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |n| {
                    Some(n.saturating_add(1))
                });
            return false;
        }

        self.outstanding.set(outstanding + 1);
        true
    }

    /// Returns the next available delivery outcome, if the worker has produced one, without blocking.
    pub fn take_result(&self) -> Option<DeliveryResult> {
        let result = self.results.try_recv().ok()?;
        self.outstanding.set(self.outstanding.get() - 1);
        Some(result)
    }

    /// Waits up to `timeout`, returning completed outcomes without losing partial results.
    /// `pending` batches remain available through a later flush or `take_result`.
    pub fn flush(&self, timeout: Duration) -> FlushResult {
        let deadline = std::time::Instant::now() + timeout;
        let mut outcomes = Vec::new();
        while self.outstanding.get() != 0 {
            let Ok(result) = self
                .results
                .recv_timeout(deadline.saturating_duration_since(std::time::Instant::now()))
            else {
                break;
            };
            self.outstanding.set(self.outstanding.get() - 1);
            outcomes.push(result);
        }

        FlushResult {
            outcomes,
            pending: self.outstanding.get(),
        }
    }

    /// Pauses or resumes delivery; a paused client still enqueues but fails every attempt.
    pub fn set_allowed(&self, allowed: bool) {
        self.allowed.store(allowed, Ordering::Release);
    }

    /// A snapshot of cumulative delivery/failure/drop counts since this client was opened.
    pub fn status(&self) -> Status {
        Status {
            delivered: self.counters.delivered.load(Ordering::Relaxed),
            failed: self.counters.failed.load(Ordering::Relaxed),
            dropped: self.counters.dropped.load(Ordering::Relaxed),
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        self.set_allowed(false);
    }
}

fn send(
    agent: &ureq::Agent,
    port: u16,
    batch_id: &str,
    body: &str,
    permitted: &dyn Fn() -> bool,
) -> Result<(), Error> {
    if !permitted() {
        return Err(Error::Paused);
    }

    let mut response = agent
        .post(format!("http://127.0.0.1:{port}{BATCH_PATH}"))
        .header("content-type", "application/json")
        .send(body)?;

    if response.status().as_u16() != 200 {
        return Err(Error::Rejected);
    }

    let bytes = response
        .body_mut()
        .with_config()
        .limit(2048)
        .read_to_vec()?;

    let ack: serde_json::Value =
        serde_json::from_slice(&bytes).map_err(|_| Error::InvalidResponse)?;

    if ack["protocolVersion"] != 1 || ack["batchId"].as_str() != Some(batch_id) {
        return Err(Error::AcknowledgementMismatch);
    }

    Ok(())
}
