//! sim-server: hosts sim-core on its own thread. The thread owns the simulation; clients talk to it only through
//! encoded sim-protocol messages over a transport: an in-memory channel (`spawn`) or loopback TCP (`tcp`).

mod checkpoint;
mod convert;
mod host;
pub mod scenario;
pub mod tcp;

use sim_core::Sim;
use sim_protocol::{ClientMessage, DecodeError, ServerMessage};
use std::sync::mpsc::{self, Receiver, RecvTimeoutError, Sender, TryRecvError};
use std::thread::JoinHandle;
use std::time::{Duration, Instant};

pub use convert::{frame, heading_deg, input, state_update};
pub use host::{Host, MAX_CATCH_UP_TICKS, Mode, RECORDING_BYTES};

/// Where a real-time server reads the time.
pub trait Clock: Send {
    /// Time since a fixed origin; never goes backwards.
    fn now(&self) -> Duration;
}

/// The operating system's monotonic clock.
pub struct SystemClock {
    start: Instant,
}

impl SystemClock {
    pub fn new() -> SystemClock {
        SystemClock {
            start: Instant::now(),
        }
    }
}

impl Default for SystemClock {
    fn default() -> Self {
        SystemClock::new()
    }
}

impl Clock for SystemClock {
    fn now(&self) -> Duration {
        self.start.elapsed()
    }
}

/// How the server's ticks are paced.
pub enum Pacing {
    /// For the game: ticks follow the clock.
    RealTime(Box<dyn Clock>),
    /// For tests and automation: one tick per input frame, as fast as frames arrive.
    Lockstep,
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConnectionError {
    /// The server has stopped or the connection is gone.
    Closed,
    Decode(DecodeError),
}

/// A client's end of any transport: send a message, wait for the next one.
pub trait Connection {
    fn send(&mut self, message: &ClientMessage) -> Result<(), ConnectionError>;
    fn recv(&mut self) -> Result<ServerMessage, ConnectionError>;
}

impl Connection for Client {
    fn send(&mut self, message: &ClientMessage) -> Result<(), ConnectionError> {
        Client::send(self, message)
    }

    fn recv(&mut self) -> Result<ServerMessage, ConnectionError> {
        Client::recv(self)
    }
}

/// The client's end of a connection to a server thread. Dropping it stops the server and waits for its thread.
pub struct Client {
    to_server: Option<Sender<Vec<u8>>>,
    from_server: Receiver<Vec<u8>>,
    thread: Option<JoinHandle<()>>,
}

impl Client {
    pub fn send(&self, message: &ClientMessage) -> Result<(), ConnectionError> {
        let sender = self.to_server.as_ref().ok_or(ConnectionError::Closed)?;
        sender
            .send(sim_protocol::encode(message))
            .map_err(|_| ConnectionError::Closed)
    }

    /// Waits for the next message from the server.
    pub fn recv(&self) -> Result<ServerMessage, ConnectionError> {
        let bytes = self
            .from_server
            .recv()
            .map_err(|_| ConnectionError::Closed)?;
        sim_protocol::decode(&bytes).map_err(ConnectionError::Decode)
    }

    /// The next message if one is waiting.
    pub fn try_recv(&self) -> Result<Option<ServerMessage>, ConnectionError> {
        match self.from_server.try_recv() {
            Ok(bytes) => sim_protocol::decode(&bytes)
                .map(Some)
                .map_err(ConnectionError::Decode),
            Err(TryRecvError::Empty) => Ok(None),
            Err(TryRecvError::Disconnected) => Err(ConnectionError::Closed),
        }
    }
}

impl Drop for Client {
    fn drop(&mut self) {
        // Closing the channel ends the server's loop.
        self.to_server = None;
        if let Some(thread) = self.thread.take() {
            let _ = thread.join();
        }
    }
}

/// Starts a server thread that owns `sim`, and returns the client's end of the connection.
pub fn spawn(sim: Sim, pacing: Pacing) -> Client {
    let (to_server, server_inbox) = mpsc::channel::<Vec<u8>>();
    let (server_outbox, from_server) = mpsc::channel::<Vec<u8>>();
    let thread = std::thread::Builder::new()
        .name("sim-server".to_string())
        .spawn(move || serve(sim, pacing, server_inbox, server_outbox))
        .expect("the operating system starts a thread");
    Client {
        to_server: Some(to_server),
        from_server,
        thread: Some(thread),
    }
}

/// The server's loop: wait for a message or for the next tick, whichever comes first; read every message waiting,
/// then run the ticks due, so each tick uses the newest controls; stop when the client is gone.
pub(crate) fn serve(sim: Sim, pacing: Pacing, inbox: Receiver<Vec<u8>>, outbox: Sender<Vec<u8>>) {
    let (mode, clock) = match pacing {
        Pacing::RealTime(clock) => (Mode::RealTime, Some(clock)),
        Pacing::Lockstep => (Mode::Lockstep, None),
    };
    let now = || clock.as_ref().map_or(Duration::ZERO, |clock| clock.now());
    let mut host = Host::new(sim, mode);
    loop {
        let first = match host.next_tick_in(now()) {
            Some(wait) => match inbox.recv_timeout(wait) {
                Ok(bytes) => Some(bytes),
                Err(RecvTimeoutError::Timeout) => None,
                Err(RecvTimeoutError::Disconnected) => return,
            },
            None => match inbox.recv() {
                Ok(bytes) => Some(bytes),
                Err(_) => return,
            },
        };
        let mut replies = Vec::new();
        let mut client_gone = false;
        let mut next = first;
        loop {
            if let Some(bytes) = next {
                replies.extend(host.handle_bytes(&bytes));
            }
            next = match inbox.try_recv() {
                Ok(bytes) => Some(bytes),
                Err(TryRecvError::Empty) => break,
                Err(TryRecvError::Disconnected) => {
                    client_gone = true;
                    break;
                }
            };
        }
        replies.extend(host.advance_to(now()));
        for reply in replies {
            if outbox.send(sim_protocol::encode(&reply)).is_err() {
                return;
            }
        }
        if client_gone {
            return;
        }
    }
}
