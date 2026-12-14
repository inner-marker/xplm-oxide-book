// Chapter 5, Commands. Like `ex4_commands` in xplm-oxide, with the handlers reaching the plugin struct.
use xplm_oxide::prelude::*;

/// The command this plugin creates.
const COUNT_COMMAND: &str = "example/commands/count";

/// X-Plane's command that pauses and unpauses the simulator.
const PAUSE_COMMAND: &str = "sim/operation/pause_toggle";

#[xplm_plugin(
    name = "Commands Plugin in Rust",
    signature = "com.example.commands",
    description = "Creates a command that counts presses, and counts uses of X-Plane's pause command.",
    new = CommandsPlugin::new,
)]
pub struct CommandsPlugin {
    /// Our handlers. Dropping one unregisters it.
    count_handler: Option<CommandHandler>,
    pause_handler: Option<CommandHandler>,
    /// How many times our command has been pressed.
    presses: u32,
    /// How many `Continue` calls the current press has had while held down.
    continue_calls: u32,
    /// How many times the pause command has been used.
    pauses: u32,
}

impl CommandsPlugin {
    fn new() -> Self {
        Self {
            count_handler: None,
            pause_handler: None,
            presses: 0,
            continue_calls: 0,
            pauses: 0,
        }
    }

    /// Runs for our own command, in each phase of a press.
    fn on_count(&mut self, phase: CommandPhase) -> CommandHandlerResult {
        match phase {
            CommandPhase::Begin => {
                self.presses = self.presses.saturating_add(1);
                self.continue_calls = 0;
            }
            CommandPhase::Continue => {
                self.continue_calls = self.continue_calls.saturating_add(1);
            }
            CommandPhase::End => {
                log!(
                    "commands: press {} released after {} Continue calls\n",
                    self.presses,
                    self.continue_calls
                );
            }
        }
        // Nobody else handles our command, so there's nothing to stop.
        CommandHandlerResult::Continue
    }

    /// Runs before X-Plane handles its pause command.
    fn on_pause(&mut self, phase: CommandPhase) -> CommandHandlerResult {
        if phase == CommandPhase::Begin {
            self.pauses = self.pauses.saturating_add(1);
            log!("commands: pause command used ({} so far)\n", self.pauses);
        }
        // Let X-Plane pause as usual. `Consume` would stop it.
        CommandHandlerResult::Continue
    }
}

impl Plugin for CommandsPlugin {
    fn plugin_start(&mut self) {
        // Create our command. The description is shown in X-Plane's keyboard and joystick settings.
        match Command::create(COUNT_COMMAND, "Count presses (book example)") {
            Ok(command) => {
                self.count_handler =
                    Some(command.register_plugin_handler::<Self>(true, Self::on_count));
            }
            Err(err) => log!("commands: couldn't create {COUNT_COMMAND}: {err}\n"),
        }

        // Find X-Plane's pause command, and handle it before X-Plane does.
        match Command::find(PAUSE_COMMAND) {
            Ok(command) => {
                self.pause_handler =
                    Some(command.register_plugin_handler::<Self>(true, Self::on_pause));
            }
            Err(err) => log!("commands: couldn't find {PAUSE_COMMAND}: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.count_handler = None;
        self.pause_handler = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
