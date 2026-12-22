//! What Toneflip has found out about a connected monitor.

use crate::description::Description;
use crate::hardware::Connected;
use crate::look::Look;
use crate::ramp::Ramp;
use std::sync::Arc;
use std::time::Duration;

#[derive(Clone, Debug)]
pub struct Screen {
    pub connected: Connected,
    /// None: the model has no description file, and the monitor did not say what it can do.
    pub description: Option<Arc<Description>>,
    /// The description comes from a file, so every setting of this model is known.
    pub full: bool,
    /// How long an answer takes. None: the monitor does not answer.
    pub time: Option<Duration>,
    /// What the monitor and the graphics card showed when this model was met for the first time.
    pub found: Option<Found>,
    /// Whether the graphics card can change vibrance and hue here.
    pub vibrance: bool,
    pub hue: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Found {
    pub look: Look,
    /// The gamma ramp, if a display calibration had bent it.
    pub calibration: Option<Ramp>,
}
