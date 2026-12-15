// Chapter 3, Flight Loops: the fragments marked `ignore` in the chapter that aren't part of the
// whole sample, checked here. Not shown in the book as a whole program.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Flight Loop Fragments",
    signature = "com.example.flight_loop_fragments",
    description = "Compile check for chapter 3's fragments."
)]
#[derive(Default)]
pub struct FlightLoopPlugin {
    calls: u32,
    closure_loop: Option<FlightLoop>,
}

impl Plugin for FlightLoopPlugin {
    fn plugin_start(&mut self) {
        let mut calls: u32 = 0;
        let flight_loop = FlightLoop::create(FlightLoopPhase::AfterFlightModel, move |_, _, _| {
            calls = calls.saturating_add(1);
            log!("closure: call {calls}\n");
            1.0
        });
        self.closure_loop = flight_loop.ok();
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {
        // Compile check only. (Here it would give `Busy`: `plugin_enable` already has the struct.)
        let result = FlightLoopPlugin::with_state(|plugin| plugin.calls);
        if let Err(err) = result {
            log!("fragments: {err}\n");
        }
    }
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
