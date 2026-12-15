// Chapter 5, Commands: the fragments marked `ignore` in the chapter that aren't part of the whole
// sample, checked here. Not shown in the book as a whole program.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Commands Fragments",
    signature = "com.example.commands_fragments",
    description = "Compile check for chapter 5's fragments."
)]
#[derive(Default)]
pub struct FragmentsPlugin {
    brakes: Option<Command>,
    handler: Option<CommandHandler>,
}

fn on_command(phase: CommandPhase) -> CommandHandlerResult {
    if phase == CommandPhase::End {
        log!("released\n");
    }
    CommandHandlerResult::Continue
}

impl Plugin for FragmentsPlugin {
    fn plugin_start(&mut self) {
        // Running a command.
        if let Ok(command) = Command::find("sim/flight_controls/landing_gear_toggle") {
            command.once();
        }

        // Holding a command down.
        self.brakes = Command::find("sim/flight_controls/brakes_regular").ok();
        // When the brakes should go on:
        if let Some(brakes) = &self.brakes {
            brakes.begin();
        }
        // ...and later, when they should come off:
        if let Some(brakes) = &self.brakes {
            brakes.end();
        }

        // A handler that doesn't need the plugin struct.
        if let Ok(command) = Command::find("sim/operation/pause_toggle") {
            self.handler = Some(command.register_handler_fn(false, on_command));
        }

        // A closure that keeps its own state.
        let mut presses: u32 = 0;
        if let Ok(command) = Command::create("example/commands/closure", "Closure example") {
            self.handler = Some(command.register_handler(true, move |phase| {
                if phase == CommandPhase::Begin {
                    presses = presses.saturating_add(1);
                    log!("closure: press {presses}\n");
                }
                CommandHandlerResult::Continue
            }));
        }
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
