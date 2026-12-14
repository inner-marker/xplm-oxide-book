// Chapter 7, Plugin State and Messages: the fragments marked `ignore` in the chapter, checked here.
// Not shown in the book as a whole program.
use std::cell::Cell;
use std::rc::Rc;
use std::sync::mpsc::{self, Receiver};

use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "State Fragments",
    signature = "com.example.state_fragments",
    description = "Compile check for chapter 7's fragments."
)]
#[derive(Default)]
pub struct MyPlugin {
    presses: u32,
    handler: Option<CommandHandler>,
    shared_handler: Option<CommandHandler>,
    shared_presses: Rc<Cell<u32>>,
    results: Option<Receiver<String>>,
    flight_loop: Option<FlightLoop>,
}

impl MyPlugin {
    fn with_state_in_a_closure(&mut self) {
        if let Ok(command) = Command::create("example/state/press", "Count a press") {
            self.handler = Some(command.register_handler(true, |phase| {
                if phase == CommandPhase::End {
                    let result = MyPlugin::with_state(|plugin| {
                        plugin.presses = plugin.presses.saturating_add(1);
                        plugin.presses
                    });
                    match result {
                        Ok(presses) => log!("state: {presses} presses\n"),
                        // The plugin struct is in use further up the call stack.
                        Err(StateError::Busy) => log!("state: busy, press not counted\n"),
                        // Before `plugin_start` or after `plugin_stop`: nothing to do.
                        Err(StateError::NotLoaded) => {}
                    }
                }
                CommandHandlerResult::Continue
            }));
        }
    }

    fn shared_cell(&mut self) {
        // One copy for the plugin struct, one for the closure.
        let presses = Rc::new(Cell::new(0_u32));
        let presses_in_closure = Rc::clone(&presses);

        if let Ok(command) = Command::create("example/state/shared", "Count a press") {
            self.shared_handler = Some(command.register_handler(true, move |phase| {
                if phase == CommandPhase::End {
                    presses_in_closure.set(presses_in_closure.get().saturating_add(1));
                }
                CommandHandlerResult::Continue
            }));
        }
        self.shared_presses = presses;
    }

    fn worker_thread(&mut self) {
        let (sender, receiver) = mpsc::channel();
        // The thread does slow work without the SDK, then sends the result back.
        let _worker = std::thread::spawn(move || {
            let report = String::from("finished");
            if sender.send(report).is_err() {
                // The plugin stopped and dropped the receiver: nobody wants the result now.
            }
        });
        self.results = Some(receiver);

        // A flight loop on the main thread picks the result up.
        match FlightLoop::create_plugin_fn::<Self>(FlightLoopPhase::AfterFlightModel, Self::check_results) {
            Ok(flight_loop) => {
                flight_loop.schedule_seconds(1.0, true);
                self.flight_loop = Some(flight_loop);
            }
            Err(err) => log!("state: couldn't create the flight loop: {err}\n"),
        }
    }

    fn check_results(&mut self, _: f32, _: f32, _: i32) -> f32 {
        if let Some(results) = &self.results
            && let Ok(report) = results.try_recv()
        {
            log!("state: the worker says {report}\n");
            return 0.0;
        }
        1.0
    }
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        self.with_state_in_a_closure();
        self.shared_cell();
        self.worker_thread();
        log!("state: {} shared presses\n", self.shared_presses.get());
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
