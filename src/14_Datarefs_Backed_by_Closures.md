# Datarefs Backed by Closures

[Datarefs](./4_Datarefs.md#creating-a-dataref) showed how to create a [dataref](./Glossary.md#dataref) that stores a value. This chapter's datarefs store nothing. Every read runs a Rust [closure](./Glossary.md#closure) that gives the value, and every write runs another that decides what to do with it. That lets a dataref do these things:

- Give a value worked out when it's read, such as a conversion of another dataref.
- Check what's written to it, and refuse or correct bad values.
- Be read-only, so other plugins and aircraft can read it but not change it.
- Be readable as more than one type.

The library calls these **published datarefs** (`PublishedDataRef`). They work on any X-Plane 12. The library's matching example is [`ex20_closure_datarefs`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex20_closure_datarefs.rs).

This chapter assumes you've read [Datarefs](./4_Datarefs.md) and know Rust closures.

## The Code

```rust,no_run
use std::cell::Cell;
use std::rc::Rc;

use xplm_oxide::prelude::*;

/// The aircraft's true airspeed, in meters per second, and its vertical speed, in feet per minute.
const TRUE_AIRSPEED: &str = "sim/flightmodel/position/true_airspeed";
const VERTICAL_SPEED: &str = "sim/flightmodel/position/vh_ind_fpm";

/// The datarefs this plugin publishes.
const AIRSPEED_KT: &str = "example/ch14/airspeed_kt";
const BRIGHTNESS: &str = "example/ch14/brightness";
const STATUS: &str = "example/ch14/status";

/// Knots per meter per second.
const KNOTS_PER_MPS: f32 = 1.943_844;
/// A vertical speed beyond this, in feet per minute, counts as climbing or descending.
const LEVEL_FPM: f32 = 100.0;
/// How often the flight loop works out the status, in seconds.
const STATUS_INTERVAL: f32 = 1.0;
/// The brightness setting until someone writes it.
const DEFAULT_BRIGHTNESS: f32 = 0.5;

#[xplm_plugin(
    name = "Published Datarefs Plugin in Rust",
    signature = "com.example.published-datarefs",
    description = "Publishes datarefs whose reads and writes run Rust closures.",
    new = PublishedPlugin::new,
)]
pub struct PublishedPlugin {
    /// The `brightness` setting, read and written through its dataref.
    brightness: f32,
    /// The published datarefs. Dropping them unregisters them.
    published: Vec<PublishedDataRef>,
    /// Works out the status once a second.
    flight_loop: Option<FlightLoop>,
}

impl PublishedPlugin {
    fn new() -> Self {
        Self {
            brightness: DEFAULT_BRIGHTNESS,
            published: Vec::new(),
            flight_loop: None,
        }
    }

    /// `brightness`'s read closure.
    fn brightness(&mut self) -> f32 {
        self.brightness
    }

    /// `brightness`'s write closure: ignore NaN, and keep the value between 0 and 1.
    fn set_brightness(&mut self, value: f32) {
        if value.is_nan() {
            log!("published: ignored a NaN brightness\n");
            return;
        }
        let clamped = value.clamp(0.0, 1.0);
        log!("published: brightness set to {clamped} (written: {value})\n");
        self.brightness = clamped;
    }
}

/// `airspeed_kt`: the true airspeed in knots, worked out on every read. Readable as a float or
/// a double.
fn publish_airspeed() -> Result<PublishedDataRef, String> {
    // Each closure owns what it uses, so each gets its own handle.
    let for_float = DataRefFloat::find(TRUE_AIRSPEED).map_err(|err| err.to_string())?;
    let for_double = DataRefFloat::find(TRUE_AIRSPEED).map_err(|err| err.to_string())?;
    PublishedDataRef::builder(AIRSPEED_KT)
        .read_float(move || for_float.get() * KNOTS_PER_MPS)
        .read_double(move || f64::from(for_double.get() * KNOTS_PER_MPS))
        .register()
        .map_err(|err| err.to_string())
}

/// `brightness`: a setting in the plugin struct, checked when it's written.
fn publish_brightness() -> Result<PublishedDataRef, String> {
    PublishedDataRef::builder(BRIGHTNESS)
        .read_float_plugin_fn::<PublishedPlugin>(PublishedPlugin::brightness)
        .write_float_plugin_fn::<PublishedPlugin>(PublishedPlugin::set_brightness)
        .register()
        .map_err(|err| err.to_string())
}

/// `status`: text the flight loop stores, which the read closure only copies.
fn publish_status(status: &Rc<Cell<&'static str>>) -> Result<PublishedDataRef, String> {
    let status = Rc::clone(status);
    PublishedDataRef::builder(STATUS)
        .read_byte_array(move |out| {
            out.extend_from_slice(status.get().as_bytes());
            // A C string's end, so readers see where the text stops.
            out.push(0);
        })
        .register()
        .map_err(|err| err.to_string())
}

/// The flight loop: once a second, work out the status from the vertical speed.
fn create_flight_loop(status: Rc<Cell<&'static str>>) -> Result<FlightLoop, String> {
    let vertical_speed = DataRefFloat::find(VERTICAL_SPEED).map_err(|err| err.to_string())?;
    let flight_loop = FlightLoop::create(FlightLoopPhase::AfterFlightModel, move |_, _, _| {
        let fpm = vertical_speed.get();
        let text = if fpm > LEVEL_FPM {
            "climbing"
        } else if fpm < -LEVEL_FPM {
            "descending"
        } else {
            "level"
        };
        status.set(text);
        STATUS_INTERVAL
    })
    .map_err(|err| err.to_string())?;
    flight_loop.schedule_seconds(STATUS_INTERVAL, true);
    Ok(flight_loop)
}

impl Plugin for PublishedPlugin {
    fn plugin_start(&mut self) {
        // The status, shared by the flight loop (which writes it) and `status`'s read closure.
        let status = Rc::new(Cell::new("level"));

        for result in [
            publish_airspeed(),
            publish_brightness(),
            publish_status(&status),
        ] {
            match result {
                Ok(dataref) => self.published.push(dataref),
                Err(err) => log!("published: couldn't publish a dataref: {err}\n"),
            }
        }
        log!("published: {} datarefs under example/ch14\n", self.published.len());

        match create_flight_loop(status) {
            Ok(flight_loop) => self.flight_loop = Some(flight_loop),
            Err(err) => log!("published: couldn't start the flight loop: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        // Stop the flight loop, then unregister the datarefs.
        self.flight_loop = None;
        self.published.clear();
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

The plugin publishes three datarefs under `example/ch14/`:

| Dataref | Type | Value |
| --- | --- | --- |
| `airspeed_kt` | float and double, read-only | The true airspeed in knots, worked out on every read |
| `brightness` | float, writable | A setting kept in the plugin struct, kept between 0 and 1 |
| `status` | bytes (text), read-only | "climbing", "descending" or "level", worked out once a second |

To watch them, use a dataref browser plugin such as DataRefTool and search for `example/ch14`. Write a value to `brightness` there, and [`Log.txt`](./Glossary.md#logtxt) gets a line like `published: brightness set to 1 (written: 7)`.

## Stored or Published

| | Stored (`DataRefFloat::create`, …) | Published (`PublishedDataRef`) |
| --- | --- | --- |
| The value | Kept by the dataref, and you change it with `set` | Given by your read closure, on every read |
| Writes by others | Change the value, unchecked | Run your write closure, which decides |
| Read-only | Not possible | Leave out the write closure |
| Types | One | One or more (int, float, double, arrays, bytes) |
| Cost of a read | Small | Small, plus whatever your closure does |

Use a stored dataref when the value changes only when you set it, and anyone may change it. Use a published one when the value is worked out from something else, or writes must be checked.

## Building a Dataref

```rust,ignore
fn publish_brightness() -> Result<PublishedDataRef, String> {
    PublishedDataRef::builder(BRIGHTNESS)
        .read_float_plugin_fn::<PublishedPlugin>(PublishedPlugin::brightness)
        .write_float_plugin_fn::<PublishedPlugin>(PublishedPlugin::set_brightness)
        .register()
        .map_err(|err| err.to_string())
}
```

1. `PublishedDataRef::builder(name)` starts a dataref. **Pick a name that's yours,** as for a stored dataref. Never use `sim/`, which is X-Plane's.
2. Each `read_*` method adds a type, with the closure that gives its value.
3. Each `write_*` method makes that type writable, with the closure that gets what's written. A type needs its read closure first.
4. `register()` registers the dataref with X-Plane, and returns the `PublishedDataRef` [handle](./Glossary.md#handle). Other plugins can find it straight away.

`register` fails with a `PublishError`:

| Error | Why |
| --- | --- |
| `NameContainsNul` | The name has a NUL byte in it. |
| `NoReadClosure` | No `read_*` closure. A dataref needs at least one type. |
| `WriteWithoutRead` | A `write_*` closure for a type with no `read_*` closure. |
| `RegisterFailed` | X-Plane refused to register it. |

**A read-only dataref has no write closures.** `airspeed_kt` and `status` have none, so writes to them are ignored. Here's another, which counts its own reads (a closure can keep state of its own):

```rust,ignore
fn read_only() -> Result<PublishedDataRef, PublishError> {
    // How many times it has been read: a read closure can keep state of its own.
    let reads = Cell::new(0);
    PublishedDataRef::builder("example/ch14/read_count")
        .read_int(move || {
            reads.set(reads.get() + 1);
            reads.get()
        })
        .register()
}
```

## Writes

A write closure gets the value written, and does whatever it likes with it. It can keep it, correct it, ignore it, or act on it.

```rust,ignore
fn set_brightness(&mut self, value: f32) {
    if value.is_nan() {
        log!("published: ignored a NaN brightness\n");
        return;
    }
    let clamped = value.clamp(0.0, 1.0);
    log!("published: brightness set to {clamped} (written: {value})\n");
    self.brightness = clamped;
}
```

`brightness` ignores NaN ("not a number", which a float can hold) and keeps the rest between 0 and 1. Whoever wrote it reads back the corrected value, because the dataref's value is whatever the read closure says.

## Several Types

`airspeed_kt` has two read closures, so other plugins can read it as a float or as a double:

```rust,ignore
fn publish_airspeed() -> Result<PublishedDataRef, String> {
    // Each closure owns what it uses, so each gets its own handle.
    let for_float = DataRefFloat::find(TRUE_AIRSPEED).map_err(|err| err.to_string())?;
    let for_double = DataRefFloat::find(TRUE_AIRSPEED).map_err(|err| err.to_string())?;
    PublishedDataRef::builder(AIRSPEED_KT)
        .read_float(move || for_float.get() * KNOTS_PER_MPS)
        .read_double(move || f64::from(for_double.get() * KNOTS_PER_MPS))
        .register()
        .map_err(|err| err.to_string())
}
```

The types are int (`read_int`), float (`read_float`), double (`read_double`), int array (`read_int_array`), float array (`read_float_array`) and bytes (`read_byte_array`). Every one has a `write_*` and a `*_plugin_fn` form.

Each closure is `move`, and owns what it uses. Both closures here need the sim's airspeed, so each finds its own handle to it.

## Text and Arrays

An array's read closure gets an empty `Vec` and fills it with the whole array. `status` is text, published as bytes:

```rust,ignore
fn publish_status(status: &Rc<Cell<&'static str>>) -> Result<PublishedDataRef, String> {
    let status = Rc::clone(status);
    PublishedDataRef::builder(STATUS)
        .read_byte_array(move |out| {
            out.extend_from_slice(status.get().as_bytes());
            // A C string's end, so readers see where the text stops.
            out.push(0);
        })
        .register()
        .map_err(|err| err.to_string())
}
```

- **End text with a `0` byte.** X-Plane and dataref tools read text as a C string, which ends there.
- The library answers X-Plane's questions (how long is the array? what's from offset 3?) from what the closure filled in. The closure usually runs twice per read, once for the length and once for the values. The library keeps the `Vec`, so it doesn't allocate once it has grown.

An array's write closure gets the offset of the first value written, and the values. A writer can change part of the array, so the closure places the values from that offset:

```rust,ignore
fn writable_array() -> Result<PublishedDataRef, PublishError> {
    // Four switch positions, which other plugins can read and set.
    let switches = Rc::new(RefCell::new(vec![0.0_f32; 4]));
    let (read, write) = (Rc::clone(&switches), Rc::clone(&switches));
    PublishedDataRef::builder("example/ch14/switches")
        .read_float_array(move |out| {
            if let Ok(switches) = read.try_borrow() {
                out.extend_from_slice(&switches);
            }
        })
        .write_float_array(move |offset, values| {
            let Ok(mut switches) = write.try_borrow_mut() else {
                return;
            };
            // Only the values that fall inside the array; a write past its end is cut short.
            let slots = switches.iter_mut().skip(offset);
            for (slot, value) in slots.zip(values) {
                *slot = *value;
            }
        })
        .register()
}
```

`try_borrow` and `try_borrow_mut` return an error rather than [panicking](./Glossary.md#panic) if the array is already borrowed. The closures then do nothing.

## Where the State Lives

A closure's value has to come from somewhere. There are two places to keep it.

**Outside the plugin struct,** in an `Rc<Cell<_>>` (or `Rc<RefCell<_>>`) shared by everything that uses it. `status` works this way. The [flight loop](./Glossary.md#flight-loop) writes the text, and the read closure reads it. The [`Rc` and `Cell`](./Glossary.md#rc-and-cell) are what let two closures share one value. A setting can live there too:

```rust,ignore
fn captured_setting() -> Result<PublishedDataRef, PublishError> {
    // A setting kept in an `Rc<Cell<_>>` instead of the plugin struct.
    let volume = Rc::new(Cell::new(1.0_f32));
    let (read, write) = (Rc::clone(&volume), Rc::clone(&volume));
    PublishedDataRef::builder("example/ch14/volume")
        .read_float(move || read.get())
        .write_float(move |value| {
            if !value.is_nan() {
                write.set(value.clamp(0.0, 1.0));
            }
        })
        .register()
}
```

**In the [plugin struct](./Glossary.md#plugin-struct),** reached with the `*_plugin_fn` methods. For example, `read_float_plugin_fn::<PublishedPlugin>(PublishedPlugin::brightness)` calls that method on the plugin struct for each read. `brightness` works this way, so the rest of the plugin sees the setting as `self.brightness`.

**A `*_plugin_fn` closure can't run while the plugin struct is in use.** A plugin might read its own dataref from one of its own [callbacks](./Glossary.md#callback), such as its flight loop or a menu [handler](./Glossary.md#handler). The struct is then busy, and the reader gets the last value instead (see below). So choose like this:

- Use `*_plugin_fn` for values that only other plugins and aircraft read or write, like `brightness`.
- Keep state outside the plugin struct, as `status` does, if the plugin reads or writes its own dataref through X-Plane.

## When the Closures Run

**The closures run whenever anyone reads or writes the dataref,** inside their read or write call. That includes other plugins, aircraft (an instrument, an animation), dataref tools, X-Plane itself, and your own plugin. It can be at any moment in a [frame](./Glossary.md#frame), such as before or after your flight loop, while X-Plane draws, or inside another plugin's callback. An object animation reads its dataref once for each copy of the object, every frame.

**So keep read closures cheap.** The library measured a read on an Apple Silicon Mac with X-Plane 12.4.4:

| Read | Time |
| --- | --- |
| A sim dataref | about 12 ns |
| A stored dataref | about 15 ns |
| A published dataref | about 19 ns (21 ns with `*_plugin_fn`) |
| A published array of 8 floats | about 62 ns |

Arithmetic like `airspeed_kt`'s costs nothing extra worth counting. But a closure that allocates, formats text, logs or finds a dataref by name takes microseconds, and a thousand reads a frame of that is a stutter.

**Do the slow work in a flight loop, and have the closure return the stored result.** That's what `status` does. The flight loop decides the text once a second, and the read closure copies it.

## When a Closure Can't Run

A closure doesn't run in these cases:

- It reads or writes its own dataref, directly or through something it calls (a [re-entrant call](./Glossary.md#re-entrant-call)).
- It's a `*_plugin_fn` closure, and the plugin struct is busy or the plugin isn't loaded.
- It's called from a [thread](./Glossary.md#thread) other than X-Plane's [main thread](./Glossary.md#main-thread).

Then a read gets the **last value** the closure gave, and a write is dropped. Before the first read, that's 0. For an array, it's what the last read filled in. The library logs the first time it happens, not every time, because a dataref can be read every frame.

**A panic in a closure gives the reader the last value.** The panic is caught and logged, every time.

## Unregistering

**Dropping the `PublishedDataRef` unregisters the dataref,** as for a stored one. It becomes [orphaned](./Glossary.md#orphaned-dataref) until it's registered again. The sample keeps the handles in a `Vec` in the plugin struct, and in `plugin_stop` stops the flight loop, then clears the `Vec`.

Don't drop it inside one of its own closures. The dataref is unregistered, but the closures are leaked (kept in memory for good) rather than freed while they're running.

Create, use and drop published datarefs on the main thread. The handle isn't `Send`, so Rust stops you moving it to another thread.

## What Hasn't Been Tried

`ex20_closure_datarefs` has been run in X-Plane 12.4.4 on macOS, and the library's test bench checks published datarefs there. This chapter's sample and fragments have been compiled, not run.
