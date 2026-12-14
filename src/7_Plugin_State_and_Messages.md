# Plugin State and Messages

The chapters so far used the [plugin struct](./Glossary.md#plugin-struct) from [callbacks](./Glossary.md#callback) without looking closely at how that works. This chapter does. It also covers the messages X-Plane sends a plugin when something happens in the simulator, such as an aircraft loading.

It assumes the [Flight Loops](./3_Flight_Loops.md) and [Commands](./5_Commands.md) chapters, which introduced [`with_state`](./Glossary.md#with_state) and `StateError::Busy`. The library's example that handles X-Plane's messages is [`ex15_planes`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex15_planes.rs).

## The code

This plugin logs every message X-Plane sends it, and counts how many times the user's aircraft has been loaded:

```rust,no_run
use xplm_oxide::prelude::*;

/// X-Plane's index for the user's aircraft. AI aircraft are 1 and up.
const USER_AIRCRAFT: u32 = 0;

#[xplm_plugin(
    name = "Messages Plugin in Rust",
    signature = "com.example.messages",
    description = "Logs the messages X-Plane sends, and counts loads of the user's aircraft."
)]
#[derive(Default)]
pub struct MessagesPlugin {
    /// How many times the user's aircraft has been loaded.
    user_aircraft_loads: u32,
}

impl Plugin for MessagesPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}

    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        // Messages from other plugins mean whatever those plugins say they mean.
        if msg.from != XPLM_PLUGIN_XPLANE {
            log!("messages: message {:#x} from plugin {}\n", msg.message, msg.from);
            return;
        }

        match XPLMMessage::from_raw(msg.message, msg.as_ptr()) {
            Some(XPLMMessage::PlaneLoaded(USER_AIRCRAFT)) => {
                self.user_aircraft_loads = self.user_aircraft_loads.saturating_add(1);
                log!(
                    "messages: your aircraft loaded ({} so far)\n",
                    self.user_aircraft_loads
                );
            }
            Some(message) => log!("messages: X-Plane says {message:?}\n"),
            None => log!("messages: X-Plane sent message {:#x}\n", msg.message),
        }
    }
}
```

Load a different aircraft, and [`Log.txt`](./Glossary.md#logtxt) gets lines such as these, among others:

```text
messages: X-Plane says PlaneUnloaded(0)
messages: your aircraft loaded (2 so far)
messages: X-Plane says LiveryLoaded(0)
messages: X-Plane says AirportLoaded
```

## Messages from X-Plane

```rust,ignore
fn plugin_receive_message(&mut self, msg: PluginMessage) {
```

X-Plane tells plugins about events by sending them messages. Each one arrives in `plugin_receive_message` as a `PluginMessage`, which has three fields:

- **`from`:** the sender's plugin ID. Messages from X-Plane itself come from `XPLM_PLUGIN_XPLANE`.
- **`message`:** what the message is, as a number.
- **`data`:** an optional pointer that some messages carry. Use `msg.as_ptr()` to pass it on.

`XPLMMessage::from_raw(msg.message, msg.as_ptr())` turns one of X-Plane's messages into an enum, and reads its data for you. It returns `None` for a number it doesn't know:

| Message | Means |
| --- | --- |
| `PlaneLoaded(index)` | An aircraft was loaded. Index `0` is the user's aircraft; AI aircraft are `1` and up. |
| `PlaneUnloaded(index)` | An aircraft was unloaded. |
| `LiveryLoaded(index)` | An aircraft's livery was loaded. |
| `PlaneCrashed` | The user's aircraft crashed. |
| `AirportLoaded` | The user's aircraft was placed at a new airport. |
| `SceneryLoaded` | New scenery was loaded. |
| `AirplaneCountChanged` | The user changed the number of aircraft. |
| `WillWritePrefs` | X-Plane is about to save its preferences. Put back any setting you changed only for a while, so it isn't saved. |
| `EnteredVR`, `ExitingVR` | X-Plane is about to enter or leave VR. |
| `ReleasePlanes` | Another plugin wants to control the AI aircraft. `from` is that plugin. |
| `FmodBankLoaded`, `FmodBankUnloading` | X-Plane's sound banks were loaded, or are about to be unloaded. |
| `DatarefsAdded` | New [datarefs](./Glossary.md#dataref) exist. Only sent to plugins that ask for it. |
| `WeatherDelivered { sync }` | New weather has been delivered. Needs X-Plane 12.4.0 (`xplm430`). |

**Messages X-Plane doesn't document.** X-Plane 12.4.4 has been seen sending message `116` at start-up, which isn't in the [SDK](./Glossary.md#sdk) ([SDK discrepancy 19](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#19-x-plane-sends-an-undocumented-message-116)). `from_raw` returns `None` for it, so handle `None` by ignoring the message, or by logging it as the sample does.

Messages from other plugins mean whatever those plugins say. A later chapter, Other Plugins, covers sending and receiving them.

## Where the plugin struct lives

`#[xplm_plugin]` builds your plugin struct when X-Plane loads the plugin, and keeps it in a thread-local variable on X-Plane's **main thread**.

X-Plane calls plugins only on its main thread, one call at a time. Every [entry point](./Glossary.md#entry-point) and every callback runs there. So:

- **Fields don't have to be `Send` or `Sync`.** Keep [handles](./Glossary.md#handle) such as `FlightLoop`, `Window` or `Menu` in fields as they are. There's no `Arc` or `Mutex` to add.
- **The plugin struct can't be reached from other threads.** A thread you start yourself gets `StateError::NotLoaded` from `with_state`.
- **Call the SDK only from the main thread.** The SDK's functions aren't thread-safe. See [Doing slow work on another thread](#doing-slow-work-on-another-thread).

## Reaching the plugin struct

```rust,ignore
let result = MyPlugin::with_state(|plugin| plugin.presses);
```

`with_state` is how code that isn't a method of the plugin struct gets to it. `#[xplm_plugin]` adds it to your struct. It runs a [closure](./Glossary.md#closure) with `&mut` the plugin struct, and returns what the closure returns, as a `Result<R, StateError>`. It fails in two cases:

| Error | When | What to do |
| --- | --- | --- |
| `StateError::Busy` | The plugin struct is already in use further up the call stack: your code called X-Plane, and X-Plane called back into your plugin before returning (a [re-entrant call](./Glossary.md#re-entrant-call)). | Skip the work, or try again later. Don't loop until it's free: it won't be until you return. |
| `StateError::NotLoaded` | There's no plugin struct: before `plugin_start`, after `plugin_stop`, or on another thread. | Usually nothing. |

**The helpers call it for you.** `FlightLoop::create_plugin_fn` and `Command::register_plugin_handler` (and the other `*_plugin_fn` and `*_plugin_handler` helpers in later chapters) call `with_state` each time X-Plane calls back, and pass your method `&mut self`. They handle both errors in the way that fits the callback: a [flight loop](./Glossary.md#flight-loop) tries again next frame, a [command](./Glossary.md#command) is passed on. Prefer them where there is one.

**When there isn't a helper**, such as a closure registered with `register_handler`, or a window callback, call `with_state` yourself and handle both errors:

```rust,ignore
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
```

**Or share state without the plugin struct.** A closure can own its own state, as in the [Flight Loops](./3_Flight_Loops.md#other-ways-to-create-a-flight-loop) chapter. If the plugin struct needs to see it too, share it with `Rc<Cell<_>>` (or `Rc<RefCell<_>>` for values that aren't `Copy`). One copy goes in a field, the other moves into the closure. That never gets `Busy`, because it doesn't borrow the plugin struct at all. The library's `ex12_panel_graphics` does this:

```rust,ignore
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
```

## Messages that arrive while the plugin is busy

Some of your calls make X-Plane send messages straight away. For example, a menu [handler](./Glossary.md#handler) that loads a new aircraft for the user (with `set_users_aircraft`, in a later chapter) makes X-Plane send `PlaneUnloaded`, `PlaneLoaded`, `LiveryLoaded` and more, before that call returns. The plugin struct is still in use by the menu handler, so `plugin_receive_message` can't run then.

xplm-oxide handles this for you:

- **X-Plane's own messages are kept**, and delivered just after: as soon as the callback that caused them returns, in the order they came, before X-Plane carries on. So in the example, `plugin_receive_message` gets all of them right after the menu handler finishes.
- **`DatarefsAdded` is the exception.** Its data is only valid during X-Plane's call, so it's dropped.
- **Messages from other plugins are dropped,** with a line in `Log.txt`. Their data is usually a pointer that's only valid during the call, so they can't be kept.

## Panics

A Rust [panic](./Glossary.md#panic) must never reach X-Plane: it would crash the simulator. xplm-oxide catches panics at every entry point and every callback, and writes a line to `Log.txt` saying where. What happens next depends on where it was:

| Panic in | What happens |
| --- | --- |
| `plugin_start` | The plugin struct is dropped (so anything it registered is unregistered), and X-Plane is told the plugin failed to start. |
| `plugin_enable` | X-Plane is told the plugin couldn't be [enabled](./Glossary.md#enabled-and-disabled), so it stays disabled. |
| A flight loop | The flight loop is deactivated, as if it returned `0.0`. |
| A command handler | The command is passed on, as if the handler returned `Continue`. |
| Other callbacks | The event is treated as not handled. |

Catching the panic keeps X-Plane running, but the plugin may be left half-done. Handle errors instead of panicking: no `unwrap`, `expect` or indexing that can go out of bounds.

## Doing slow work on another thread

Everything a plugin does on the main thread holds up X-Plane's frame. For slow work, such as reading a big file or a network request, start your own thread with `std::thread::spawn`. But that thread can't use the SDK, and can't reach the plugin struct.

So send the result back to the main thread, and pick it up there, e.g. with a channel and a flight loop:

```rust,ignore
let (sender, receiver) = mpsc::channel();
// The thread does slow work without the SDK, then sends the result back.
let _worker = std::thread::spawn(move || {
    let report = String::from("finished");
    if sender.send(report).is_err() {
        // The plugin stopped and dropped the receiver: nobody wants the result now.
    }
});
self.results = Some(receiver);
```

```rust,ignore
// A flight loop on the main thread picks the result up.
fn check_results(&mut self, _: f32, _: f32, _: i32) -> f32 {
    if let Some(results) = &self.results
        && let Ok(report) = results.try_recv()
    {
        log!("state: the worker says {report}\n");
        return 0.0;
    }
    1.0
}
```

`try_recv` doesn't wait, so the flight loop never holds up the frame.
