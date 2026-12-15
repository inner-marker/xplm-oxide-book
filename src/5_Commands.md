# Commands

A [command](./Glossary.md#command) is an action in X-Plane, such as "toggle the landing gear", "pause" or "flaps down one notch". The user runs commands with keys, joystick buttons and clicks in the cockpit. Plugins can run them too, react when they run, and create new ones.

Datarefs are *values*, and commands are *actions*. A plugin that wants to know the gear's position reads a [dataref](./Glossary.md#dataref). A plugin that wants to move the gear lever the way the pilot would runs a command.

This chapter creates a command and handles it, and handles one of X-Plane's own. It uses the [plugin struct](./Glossary.md#plugin-struct) and [callbacks](./Glossary.md#callback) from the [Flight Loops](./3_Flight_Loops.md) chapter. The library's matching examples are [`ex4_commands`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex4_commands.rs) and [`ex5_three_position_switch`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex5_three_position_switch.rs), which drives a cockpit switch with two commands and a dataref.

## What a Command Is

Like datarefs, commands have permanent names that look like paths, for example `sim/flight_controls/landing_gear_toggle`. X-Plane's own start with `sim/`. Their list is in `X-Plane 12/Resources/plugins/Commands.txt`, one per line, with a description:

```text
sim/operation/pause_toggle                         Toggle simulation paused state.
```

**A command has three [phases](./Glossary.md#command-phase)**, like a button:

| Phase | When |
| --- | --- |
| `CommandPhase::Begin` | The command starts, when the key or button goes down. |
| `CommandPhase::Continue` | It's still held down. X-Plane sends this again and again until the key is released. |
| `CommandPhase::End` | It ends, when the key or button comes up. |

A quick press still gets `Begin` and `End`, and may get no `Continue` at all.

## The Code

This plugin creates a command, `example/commands/count`, that counts its presses and logs how long each one was held. It also counts uses of X-Plane's pause command, without changing what it does:

```rust,no_run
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
```

To try it, assign `example/commands/count` to a key in X-Plane's keyboard settings. Search for `example/commands`, and you'll see the description, "Count presses (book example)". Press the key, and [`Log.txt`](./Glossary.md#logtxt) gets a line like `commands: press 1 released after 12 Continue calls`. Pause and unpause the simulator, and it logs `commands: pause command used (1 so far)`.

## Creating a Command

```rust,ignore
match Command::create(COUNT_COMMAND, "Count presses (book example)") {
    // ...
}
```

`Command::create` takes the command's name and a description. X-Plane shows the description wherever the user can assign commands, such as the keyboard and joystick settings. It returns a `Result`, and fails with a `CommandCreateError` if a string contains a NUL byte, or if X-Plane refuses.

**Start the name with something that's yours.** As with datarefs, never start it with `sim/`.

**If the command already exists**, `create` returns it rather than failing. So two plugins that create the same command share it.

**A command isn't owned by the plugin that created it.** It stays after the plugin is unloaded, because other plugins may be using it. What a plugin owns is its *[handlers](./Glossary.md#handler)*.

Once it exists, the user can assign it to a key or a joystick button. An aircraft's cockpit can run it when a switch is clicked, and other plugins can find it and run it.

## Finding a Command

```rust,ignore
match Command::find(PAUSE_COMMAND) {
    // ...
}
```

`Command::find` looks a command up by name. It fails with `CommandFindError::NotFound` if no command has that name. As with datarefs, X-Plane's commands always exist when `plugin_start` runs, but another plugin's might not exist yet. Find those in `plugin_enable`, or the first time you need them.

A `Command` is only a reference to the command. Dropping it changes nothing in X-Plane, and you can `clone` it.

## Handling a Command

```rust,ignore
self.count_handler = Some(command.register_plugin_handler::<Self>(true, Self::on_count));
```

A handler is a callback that X-Plane runs when the command runs, once for each phase. `register_plugin_handler` takes two arguments:

1. **`before_xplane`**, `true` to run before X-Plane's own handling of the command, or `false` to run after it. It matters for X-Plane's commands, and for commands other plugins also handle.
2. **The handler**, here a method of the plugin struct.

It returns a `CommandHandler`.

**Keep the `CommandHandler`.** The handler stays registered for as long as the `CommandHandler` exists, and dropping it unregisters the handler. So it's a field of the plugin struct, like the flight loop.

The handler gets the phase, and returns a `CommandHandlerResult`:

- **`CommandHandlerResult::Continue`** lets the command go on to the other handlers and X-Plane. Return this unless you mean to stop it.
- **`CommandHandlerResult::Consume`** stops it here. A handler registered *before* X-Plane that returns `Consume` stops X-Plane from doing what the command normally does. That's how a plugin replaces one of X-Plane's commands with its own behavior.

**For a switch or a toggle, act once per press.** Act on `Begin` (as soon as it's pressed) or on `End` (when it's released), but not both. If you act on `Continue`, holding the key down acts again and again. `ex5_three_position_switch` acts on `End`. For something that should last as long as the key is held, like a brake, start it on `Begin` and stop it on `End`.

There are three ways to register a handler, like the three ways to create a flight loop:

| Method | The handler is | Use it when |
| --- | --- | --- |
| `register_handler(before_xplane, closure)` | A [closure](./Glossary.md#closure), `FnMut(CommandPhase) -> CommandHandlerResult`. | The handler keeps its own state, apart from the plugin struct. |
| `register_handler_fn(before_xplane, function)` | A plain function, `fn(CommandPhase) -> CommandHandlerResult`. | The handler needs no state. `ex4_commands` uses this. |
| `register_plugin_handler::<T>(before_xplane, method)` | A method of the plugin struct, `fn(&mut T, CommandPhase) -> CommandHandlerResult`. | The handler uses the plugin struct's fields. |

A [panic](./Glossary.md#panic) in a handler is caught and logged, and the command is passed on, as if the handler returned `Continue`.

## Running a Command

A plugin runs a command the same way a key does:

```rust,ignore
if let Ok(command) = Command::find("sim/flight_controls/landing_gear_toggle") {
    command.once();
}
```

`once` runs a quick press. Before it returns, each handler is called three times: `Begin`, one `Continue`, then `End`. X-Plane's header says only that the command begins and ends, so a handler that counts phases may not expect the `Continue` ([SDK discrepancy 23](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#23-xplmcommandonce-sends-a-continue-phase-too)).

To hold a command down, call `begin`, and later `end`:

```rust,ignore
// When the brakes should go on:
if let Some(brakes) = &self.brakes {
    brakes.begin();
}
// ...and later, when they should come off:
if let Some(brakes) = &self.brakes {
    brakes.end();
}
```

**Every `begin` needs an `end`**, or X-Plane treats the command as still held down. And don't call `end` on a command your plugin didn't `begin`.

Running a command is synchronous. Every handler for it, in every plugin, runs before `once`, `begin` or `end` returns.

## When Your Own Handler Doesn't Run

There's one case to know about. Say your plugin handles `example/commands/count` with `register_plugin_handler`, and your flight loop (made with `create_plugin_fn`) runs that same command with `once()`:

1. X-Plane calls the flight loop. `create_plugin_fn` gives it the plugin struct as `&mut self`.
2. The flight loop calls `once()`. X-Plane runs the command's handlers straight away, before `once()` returns.
3. Your handler needs the plugin struct too. But the flight loop still has it, and Rust can't hand out two `&mut` to the same struct. So [`with_state`](./Glossary.md#with_state) gives the handler `StateError::Busy` (see [How the Callback Reaches the Plugin Struct](./3_Flight_Loops.md#how-the-callback-reaches-the-plugin-struct)).
4. `register_plugin_handler` logs that, and passes the command on **without running your handler**.

The same happens with any callback that has the plugin struct, such as a menu handler, or another command handler. Ways around it:

- **Don't run your own command to do your own work.** Call the method that does the work directly. Run the command only for *other* plugins' and X-Plane's commands.
- **Use a handler that doesn't need the plugin struct**, `register_handler` or `register_handler_fn`.

**A handler that runs its own command** (say, `once()` on the command it handles) is called again by X-Plane while it's still running. With any of the `register_*` functions, those inner calls don't reach your handler. `xplm-oxide` logs each one and passes the command on (`Continue`).

## Stopping

```rust,ignore
fn plugin_stop(&mut self) {
    self.count_handler = None;
    self.pause_handler = None;
}
```

Dropping the `CommandHandler`s unregisters the handlers. The command itself stays, as above, but nothing in this plugin handles it anymore.
