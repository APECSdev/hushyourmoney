// daemons/fusion-coord/src/relay.rs
//
// The Nostr relay client — a small synchronous pool: one thread per
// relay over wss (rustls, webpki roots), a command channel in, the raw
// NIP-01 frames out. The pool owns NOTHING protocol-level: it speaks
// ["EVENT",…]/["REQ",…]/["EOSE",…]/["NOTICE",…]/["OK",…] and forwards
// every parsed frame to the serve loop, which dedups by event id.
//
// Reconnect with backoff; subscriptions replay on reconnect (the
// ephemeral-kind announcement mitigation — serve re-publishes —
// combines with this). Publishes queue before the first connect.
//
// The relay set is caller-supplied; the daemon family's verified public
// default (nos.lol, relay.snort.social, nostr.mom — the shuffle probe
// 2026-11-30) is the serve-mode default. Users may add relays.

use serde_json::{json, Value};
use std::sync::mpsc::{Receiver, Sender, TryRecvError};
use std::sync::mpsc::{channel, RecvTimeoutError};
use std::thread::JoinHandle;
use std::time::Duration;
use tungstenite::stream::MaybeTlsStream;
use tungstenite::{connect, Message};

#[derive(Clone, Debug)]
pub enum RelayCommand {
    Publish(Value),
    Subscribe { sub_id: String, filters: Value },
}

pub struct RelayPool {
    urls: Vec<String>,
    senders: Vec<Sender<RelayCommand>>,
    inbound: Receiver<(String, Value)>,
    _workers: Vec<JoinHandle<()>>,
}

impl RelayPool {
    /// Spawn one worker thread per relay URL.
    pub fn new(urls: Vec<String>) -> RelayPool {
        assert!(!urls.is_empty(), "relay pool needs at least one relay");
        // rustls ships without a process default provider — install the
        // ring provider once (idempotent).
        let _ = rustls::crypto::ring::default_provider().install_default();
        let mut senders = Vec::new();
        let mut workers = Vec::new();
        let (in_tx, inbound) = channel::<(String, Value)>();
        for url in urls.clone() {
            let (cmd_tx, cmd_rx) = channel::<RelayCommand>();
            let in_tx = in_tx.clone();
            let worker = std::thread::Builder::new()
                .name(format!("relay:{url}"))
                .spawn(move || relay_worker(url, cmd_rx, in_tx))
                .expect("spawn relay worker");
            senders.push(cmd_tx);
            workers.push(worker);
        }
        RelayPool { urls, senders, inbound, _workers: workers }
    }

    pub fn urls(&self) -> &[String] {
        &self.urls
    }

    /// Queue an event for publishing to every relay.
    pub fn publish(&self, event: &Value) {
        for tx in &self.senders {
            let _ = tx.send(RelayCommand::Publish(event.clone()));
        }
    }

    /// Subscribe on every relay (replayed by the workers on reconnect).
    pub fn subscribe(&self, sub_id: &str, filters: &Value) {
        for tx in &self.senders {
            let _ = tx.send(RelayCommand::Subscribe {
                sub_id: sub_id.to_string(),
                filters: filters.clone(),
            });
        }
    }

    /// Block for the next frame from any relay, or None on timeout.
    pub fn recv_timeout(&self, timeout: Duration) -> Option<(String, Value)> {
        match self.inbound.recv_timeout(timeout) {
            Ok(frame) => Some(frame),
            Err(RecvTimeoutError::Timeout) => None,
            Err(RecvTimeoutError::Disconnected) => {
                // All workers died (unreachable: workers loop forever).
                std::thread::sleep(timeout);
                None
            }
        }
    }
}

enum WorkerState {
    Connected(tungstenite::WebSocket<MaybeTlsStream<std::net::TcpStream>>),
    Disconnected,
}
fn relay_worker(
    url: String,
    cmd_rx: Receiver<RelayCommand>,
    inbound: Sender<(String, Value)>,
) {
    let mut backoff = Duration::from_secs(1);
    // Active subscriptions, replayed on every (re)connect.
    let mut subscriptions: Vec<(String, Value)> = Vec::new();
    // Publishes queued while disconnected (including before the first
    // connect).
    let mut pending: Vec<Value> = Vec::new();

    let mut state = WorkerState::Disconnected;
    loop {
        // (Re)connect while disconnected.
        while let WorkerState::Disconnected = state {
            match connect(&url) {
                Ok((mut socket, _response)) => {
                    // A short read timeout turns the blocking socket
                    // into a poll: commands stay responsive.
                    let _ = match socket.get_ref() {
                        MaybeTlsStream::Plain(tcp) => {
                            tcp.set_read_timeout(Some(Duration::from_millis(250)))
                        }
                        MaybeTlsStream::Rustls(tls) => {
                            tls.sock.set_read_timeout(Some(Duration::from_millis(250)))
                        }
                        _ => Ok(()),
                    };
                    eprintln!("[relay {url}] connected");
                    backoff = Duration::from_secs(1);
                    for (sub_id, filters) in &subscriptions {
                        let _ = socket.send(Message::text(
                            json!(["REQ", sub_id, filters]).to_string(),
                        ));
                    }
                    for event in pending.drain(..) {
                        let _ = socket.send(Message::text(json!(["EVENT", event]).to_string()));
                    }
                    state = WorkerState::Connected(socket);
                }
                Err(e) => {
                    eprintln!("[relay {url}] connect failed: {e} — retrying in {backoff:?}");
                    std::thread::sleep(backoff);
                    backoff = (backoff * 2).min(Duration::from_secs(30));
                }
            }
        }

        // Service the connected socket; `false` drops the connection.
        let healthy = {
            let WorkerState::Connected(socket) = &mut state else {
                unreachable!("the connect loop guarantees a live socket");
            };
            // Drain commands first.
            loop {
                match cmd_rx.try_recv() {
                    Ok(RelayCommand::Publish(event)) => {
                        if let Err(e) = socket.send(Message::text(json!(["EVENT", event]).to_string())) {
                            eprintln!("[relay {url}] send failed: {e}");
                            pending.push(event);
                            break false;
                        }
                    }
                    Ok(RelayCommand::Subscribe { sub_id, filters }) => {
                        subscriptions.retain(|(id, _)| id != &sub_id);
                        subscriptions.push((sub_id.clone(), filters.clone()));
                        if let Err(e) = socket.send(Message::text(
                            json!(["REQ", sub_id, filters]).to_string(),
                        )) {
                            eprintln!("[relay {url}] subscribe failed: {e}");
                            break false;
                        }
                    }
                    Err(TryRecvError::Empty) | Err(TryRecvError::Disconnected) => break true,
                }
            }
        };
        if !healthy {
            state = WorkerState::Disconnected;
            continue;
        }

        // Then poll one frame (healthy = keep the socket).
        let healthy = {
            let WorkerState::Connected(socket) = &mut state else {
                unreachable!("the connect loop guarantees a live socket");
            };
            match socket.read() {
                Ok(Message::Text(text)) => {
                    if let Ok(frame) = serde_json::from_str::<Value>(&text) {
                        let _ = inbound.send((url.clone(), frame));
                    }
                    true
                }
                Ok(Message::Close(_)) => false,
                Ok(Message::Binary(_))
                | Ok(Message::Ping(_))
                | Ok(Message::Pong(_))
                | Ok(Message::Frame(_)) => true,
                Err(e) => {
                    // Read timeouts surface as errors — only real
                    // failures drop the connection.
                    match e {
                        tungstenite::Error::Io(ref io)
                            if io.kind() == std::io::ErrorKind::WouldBlock
                                || io.kind() == std::io::ErrorKind::TimedOut => true,
                        other => {
                            eprintln!("[relay {url}] read failed: {other}");
                            false
                        }
                    }
                }
            }
        };
        if !healthy {
            state = WorkerState::Disconnected;
        }
    }
}
