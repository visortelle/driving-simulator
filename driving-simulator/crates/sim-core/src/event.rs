//! Events: things that happened during one tick, for the game and for tests to react to. The list holds the
//! events of the last tick only, so it does not depend on when a host reads it.

use serde::{Deserialize, Serialize};

use crate::{FaultKind, Selector, StarterRefusal};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum Event {
    /// The car was put back at its start position: a new attempt.
    Reset,
    /// The selector moved to this position.
    SelectorMoved(Selector),
    /// The selector was pressed toward this position, but the car did not allow it (moving, or the brake not
    /// pressed to leave P).
    SelectorRefused(Selector),
    EngineStarted,
    StarterRefused(StarterRefusal),
    /// A fault of this kind was raised (the record is in `Sim::faults`).
    Fault(FaultKind),
    /// The emergency stop's signal came: stop now.
    StopSignal,
    /// The exercise is finished.
    Finished,
}
