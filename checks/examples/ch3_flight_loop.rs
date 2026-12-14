// Chapter 3, Flight Loops. Like `ex2_flight_loop` in xplm-oxide, but the callback is a method of the plugin struct.
use xplm_oxide::prelude::*;

/// How long X-Plane waits between calls to our flight loop, in seconds.
const INTERVAL_SECONDS: f32 = 1.0;

/// Log a line every this many calls, so the log isn't flooded.
const LOG_EVERY: u32 = 10;

#[xplm_plugin(
    name = "Flight Loop Plugin in Rust",
    signature = "com.example.flight_loop",
    description = "Runs a flight loop once a second and logs every tenth call.",
    new = FlightLoopPlugin::new,
)]
pub struct FlightLoopPlugin {
    /// The flight loop. `None` until `plugin_start` creates it.
    flight_loop: Option<FlightLoop>,
    /// How many times the flight loop has run.
    calls: u32,
}

impl FlightLoopPlugin {
    fn new() -> Self {
        Self {
            flight_loop: None,
            calls: 0,
        }
    }

    /// The flight loop callback. X-Plane calls it, and it gets the plugin struct as `self`.
    fn on_flight_loop(
        &mut self,
        elapsed_since_last_call: f32,
        _elapsed_since_any_loop: f32,
        _counter: i32,
    ) -> f32 {
        self.calls = self.calls.saturating_add(1);
        if self.calls.is_multiple_of(LOG_EVERY) {
            log!(
                "flight_loop: call {}, {elapsed_since_last_call:.2} s since the last one\n",
                self.calls
            );
        }
        // Call again in INTERVAL_SECONDS seconds.
        INTERVAL_SECONDS
    }
}

impl Plugin for FlightLoopPlugin {
    fn plugin_start(&mut self) {
        match FlightLoop::create_plugin_fn::<Self>(
            FlightLoopPhase::AfterFlightModel,
            Self::on_flight_loop,
        ) {
            Ok(flight_loop) => {
                // A new flight loop doesn't run until it's scheduled.
                flight_loop.schedule_seconds(INTERVAL_SECONDS, true);
                self.flight_loop = Some(flight_loop);
            }
            // Don't panic: log it, and the plugin stays loaded without its flight loop.
            Err(err) => log!("flight_loop: couldn't create the flight loop: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        // Dropping the handle destroys the flight loop.
        self.flight_loop = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
