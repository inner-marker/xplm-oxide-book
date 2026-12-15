# Flight Loops

A plugin often has work to do while the simulator runs, such as reading a value every second or updating something every frame. X-Plane runs that kind of work in a [flight loop](./Glossary.md#flight-loop), a [callback](./Glossary.md#callback) that X-Plane calls during its frame, on a schedule you choose.

This chapter adds a flight loop to the [barebones plugin](./2_Barebones.md). It's also where the [plugin struct](./Glossary.md#plugin-struct) gets its first fields, and where a callback first reaches the plugin struct. The library's matching example is [`ex2_flight_loop`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex2_flight_loop.rs).

## The Code

This plugin runs a flight loop once a second, counts the calls in a field of the plugin struct, and logs every tenth one:

```rust,no_run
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
```

Build and install it as in [Build and Install](./2_Barebones.md#build-and-install). After about ten seconds in a flight, [`Log.txt`](./Glossary.md#logtxt) has a line like `flight_loop: call 10, 1.01 s since the last one`.

## The Plugin Struct's Fields

```rust,ignore
pub struct FlightLoopPlugin {
    flight_loop: Option<FlightLoop>,
    calls: u32,
}
```

The struct now keeps two things while the plugin runs:

- **`flight_loop`**, the [handle](./Glossary.md#handle) X-Plane gave us for the flight loop. The flight loop exists for as long as the handle does. Dropping the handle destroys the flight loop. So the handle has to be kept somewhere that lives as long as the plugin, and the plugin struct is that place. It's an `Option` because the flight loop is created in `plugin_start`, after the struct is built.
- **`calls`**, ordinary data that the callback updates.

## Building the Struct with `new`

```rust,ignore
#[xplm_plugin(
    // ...
    new = FlightLoopPlugin::new,
)]
```

The barebones plugin was built with `Default::default()`. This one names a function instead, with the [attribute](./Glossary.md#attribute)'s `new` argument. `xplm-oxide` calls it when X-Plane loads the plugin, right before `plugin_start`.

Here `#[derive(Default)]` would build the same struct. `new` is for when the starting values aren't the defaults, or when you want to see them written out. It must take no arguments and return the struct.

Keep `new` to plain starting values, and create flight loops, find [datarefs](./Glossary.md#dataref) and so on in `plugin_start`. Those can fail, and `plugin_start` is where the plugin is running and can log what went wrong and carry on.

## Creating the Flight Loop

```rust,ignore
match FlightLoop::create_plugin_fn::<Self>(
    FlightLoopPhase::AfterFlightModel,
    Self::on_flight_loop,
) {
    Ok(flight_loop) => {
        flight_loop.schedule_seconds(INTERVAL_SECONDS, true);
        self.flight_loop = Some(flight_loop);
    }
    Err(err) => log!("flight_loop: couldn't create the flight loop: {err}\n"),
}
```

`FlightLoop::create_plugin_fn` takes two arguments:

1. **The phase**, when in X-Plane's frame the callback runs.
   - `FlightLoopPhase::BeforeFlightModel` runs before X-Plane works out the physics for this frame. Some [SDK](./Glossary.md#sdk) calls must be made here. For example, the weather API works only from a before-flight-model flight loop (see `ex16_weather`).
   - `FlightLoopPhase::AfterFlightModel` runs after the physics. Use it to read the results, or to adjust them by writing datarefs. The SDK warns against creating things or initializing in this phase. Don't start or change the flight from here either, or create or drop 3D objects. Later chapters ([Aircraft and Flights](./19_Aircraft_and_Flights.md) and [3D Objects](./23_3D_Objects.md)) say which calls that covers.

   If a flight loop changes the sim, use `BeforeFlightModel`. This chapter's sample only counts and logs, so either phase works.
2. **The callback**, here `Self::on_flight_loop`, a method of the plugin struct.

It returns a `Result`, because X-Plane can refuse to create the flight loop.

**Handle the error instead of unwrapping it.** A [panic](./Glossary.md#panic) in `plugin_start` doesn't crash X-Plane (`xplm-oxide` catches it), but the plugin doesn't start at all. Logging the error and carrying on leaves the rest of the plugin working.

## Scheduling It

A new flight loop doesn't run until you schedule it. `FlightLoop` has these methods:

| Method | The next call |
| --- | --- |
| `schedule_seconds(seconds, relative_to_now)` | After `seconds` seconds. |
| `schedule_loops(loops, relative_to_now)` | After `loops` flight loops (frames). |
| `schedule_every_frame()` | At the next flight loop. |
| `schedule(interval, relative_to_now)` | X-Plane's raw form. A positive `interval` is seconds, a negative one is flight loops. |
| `deactivate()` | Not until it's scheduled again. The flight loop still exists. |

`relative_to_now` says what the time counts from. With `true`, it counts from now. With `false`, it counts from the last time the callback ran (or from when it was created, if it hasn't run yet). Use `true` unless you have a reason not to.

Scheduling with `0` seconds or `0` loops deactivates the flight loop.

## The Callback

```rust,ignore
fn on_flight_loop(
    &mut self,
    elapsed_since_last_call: f32,
    _elapsed_since_any_loop: f32,
    _counter: i32,
) -> f32 {
    // ...
    INTERVAL_SECONDS
}
```

The callback for `create_plugin_fn` is a method of the plugin struct, so it gets `&mut self` and can use and change the struct's fields. X-Plane passes it three more values:

| Argument | What it is |
| --- | --- |
| `elapsed_since_last_call` | Seconds of real time since this callback last ran. |
| `elapsed_since_any_loop` | Seconds of real time since X-Plane last ran any flight loop. |
| `counter` | X-Plane's flight loop counter. It goes up by one every flight loop, whether or not your callback ran, so it counts frames, not your calls. |

The SDK itself says these aren't very useful for timing. For simulator time, read a dataref (see [Datarefs](./4_Datarefs.md)).

**The return value schedules the next call**, in the same form as `schedule`:

| Return | The next call |
| --- | --- |
| A positive number | After that many seconds. |
| A negative number | After that many flight loops. `-1.0` is the next frame. |
| `0.0` | None. The flight loop is deactivated until you schedule it again. |

X-Plane calls a timed callback at the first frame after the time is up, never before. So a callback returning `1.0` runs a little more than a second apart (`1.01 s` in the log line above).

**Run as rarely as you can.** Every callback costs frame time, even one that does nothing. If a value needs checking only once a second, don't check it every frame. Return `0.0` when the callback has nothing to do, and schedule it again when it does.

**A panic in a callback deactivates the flight loop.** The panic is caught and logged, and the flight loop stops as if the callback returned `0.0`.

## How the Callback Reaches the Plugin Struct

X-Plane calls the callback, not your code, so how does it get `&mut self`? `#[xplm_plugin]` keeps the plugin struct in storage of its own, and `create_plugin_fn` looks it up each time X-Plane calls the flight loop. It does that with [`with_state`](./Glossary.md#with_state), which the attribute adds to your struct:

```rust,ignore
let result = FlightLoopPlugin::with_state(|plugin| plugin.calls);
```

`with_state` runs the [closure](./Glossary.md#closure) with `&mut` the plugin struct, and returns a `Result`. It fails in two cases (a `StateError`):

- **`StateError::Busy`** means the plugin struct is already in use further up the call stack. This happens when your code calls X-Plane, and X-Plane calls one of your callbacks before returning. For example, plugin code inside `with_state` calls `Command::once` on a [command](./Glossary.md#command) that the same plugin handles. X-Plane runs the [handler](./Glossary.md#handler) before `once` returns. Rust can't give out a second `&mut` to the same struct, so the inner callback gets `Busy` instead of the struct.
- **`StateError::NotLoaded`** means the plugin struct doesn't exist (before `plugin_start`, or after `plugin_stop`).

`create_plugin_fn` handles both for you. If the struct is busy, it logs that and tries again next frame (it returns `-1.0`). If the plugin isn't loaded, it deactivates the flight loop (returns `0.0`). `xplm-oxide`'s other `*_plugin_fn` helpers also handle both cases for you, in the way that suits their callback. When you call `with_state` yourself, you handle the `Result`.

## Other Ways to Create a Flight Loop

`create_plugin_fn` is the one to use when the callback needs the plugin struct. There are two others:

| Function | The callback is | Use it when |
| --- | --- | --- |
| `FlightLoop::create(phase, closure)` | A closure, `FnMut(f32, f32, i32) -> f32`. It can own data it moved in. | The callback keeps its own state, apart from the plugin struct. |
| `FlightLoop::create_fn(phase, function)` | A plain function, `fn(f32, f32, i32) -> f32`. | The callback needs no state. `ex2_flight_loop` uses this. |
| `FlightLoop::create_plugin_fn::<T>(phase, method)` | A method of the plugin struct, `fn(&mut T, f32, f32, i32) -> f32`. | The callback uses the plugin struct's fields. |

For example, a closure that keeps its own count:

```rust,ignore
let mut calls: u32 = 0;
let flight_loop = FlightLoop::create(FlightLoopPhase::AfterFlightModel, move |_, _, _| {
    calls = calls.saturating_add(1);
    log!("closure: call {calls}\n");
    1.0
});
```

All three return the same `Result<FlightLoop, FlightLoopCreateError>`, and the flight loop is scheduled, kept and dropped the same way.

## Stopping It

```rust,ignore
fn plugin_stop(&mut self) {
    self.flight_loop = None;
}
```

Setting the field to `None` drops the handle, which destroys the flight loop. This line isn't strictly needed. `xplm-oxide` drops the whole plugin struct after `plugin_stop`, and the handle with it. The line makes the cleanup easy to see.

To stop a flight loop for a while without destroying it, call `deactivate()`, or return `0.0` from the callback.

**To stop it from inside its own callback, return `0.0`** rather than dropping the handle (`self.flight_loop = None`). Dropping it there is safe. X-Plane destroys the flight loop, but the callback is still running, so `xplm-oxide` can't free it. It's leaked instead, and a line goes to `Log.txt`. The same goes for a `CommandHandler` or a `Menu` dropped inside its own handler.
