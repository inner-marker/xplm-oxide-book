# Datarefs

[Datarefs](./Glossary.md#dataref) are how a plugin reads and changes what's going on in the simulator, such as the aircraft's position, a radio frequency or a switch in the cockpit. A plugin can also create datarefs of its own, for other plugins, or for an aircraft's cockpit, to read.

This chapter reads one of X-Plane's datarefs, and creates one of its own. It builds on the [flight loop](./3_Flight_Loops.md) from the last chapter. The library's matching example is [`ex3_flight_loop_with_datarefs`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex3_flight_loop_with_datarefs.rs).

## What a Dataref Is

Each dataref has a name that looks like a file path, for example `sim/flightmodel/position/elevation`. Names are permanent. The same name means the same value in every X-Plane run. X-Plane's own datarefs start with `sim/`.

Each dataref also has a type. It can be an `int`, a `float`, a `double`, an array of `int`s or `float`s, or an array of bytes (often a string). A dataref can have more than one type. Many are both `float` and `double`, and then you can read either.

To find a dataref's type, units and whether you can write it, look it up in X-Plane's list. It's in `X-Plane 12/Resources/plugins/DataRefs.txt`, one dataref per line:

```text
sim/flightmodel/position/elevation	double	n	meters	The elevation above MSL of the aircraft
```

The columns are the name, the type, whether it's writable (`y` or `n`), the units, and a description. So `elevation` is a read-only `double`, in meters. The same list is on [X-Plane's developer site](https://developer.x-plane.com/datarefs/), but the file is the one that matches your X-Plane.

**Using a dataref takes two steps.** First you *find* it by name, once, which gives you a [handle](./Glossary.md#handle). Then you read or write the value through the handle, as often as you like. The [SDK](./Glossary.md#sdk) calls finding "relatively expensive", and reading through a handle cheap (about two function calls). So find each dataref once and keep the handle, as you did with the [flight loop](./Glossary.md#flight-loop).

## The Code

This plugin finds X-Plane's elevation dataref, and creates one of its own, `example/datarefs/elevation_feet`. Every five seconds, it reads the elevation in meters, converts it to feet, writes it to its own dataref, and logs it.

```rust,no_run
use xplm_oxide::prelude::*;

/// X-Plane's dataref for the aircraft's elevation above sea level, in meters (a double).
const ELEVATION_DATAREF: &str = "sim/flightmodel/position/elevation";

/// The dataref this plugin creates, with the same elevation in feet.
const ELEVATION_FEET_DATAREF: &str = "example/datarefs/elevation_feet";

/// One foot is exactly 0.3048 meters.
const METERS_PER_FOOT: f64 = 0.3048;

/// How often the flight loop runs, in seconds.
const INTERVAL_SECONDS: f32 = 5.0;

#[xplm_plugin(
    name = "Datarefs Plugin in Rust",
    signature = "com.example.datarefs",
    description = "Reads the aircraft's elevation and publishes it in feet.",
    new = DatarefsPlugin::new,
)]
pub struct DatarefsPlugin {
    flight_loop: Option<FlightLoop>,
    /// X-Plane's elevation dataref, which we read.
    elevation_meters: Option<DataRefDouble>,
    /// Our own dataref, which we create and write.
    elevation_feet: Option<DataRefDouble>,
}

impl DatarefsPlugin {
    fn new() -> Self {
        Self {
            flight_loop: None,
            elevation_meters: None,
            elevation_feet: None,
        }
    }

    fn on_flight_loop(&mut self, _since_last_call: f32, _since_any_loop: f32, _counter: i32) -> f32 {
        let Some(elevation_meters) = &self.elevation_meters else {
            // Without X-Plane's dataref there's nothing to do: stop the flight loop.
            return 0.0;
        };
        let feet = elevation_meters.get() / METERS_PER_FOOT;

        if let Some(elevation_feet) = &self.elevation_feet
            && let Err(err) = elevation_feet.set(feet)
        {
            log!("datarefs: couldn't write {ELEVATION_FEET_DATAREF}: {err}\n");
        }
        log!("datarefs: elevation {feet:.0} ft\n");

        INTERVAL_SECONDS
    }
}

impl Plugin for DatarefsPlugin {
    fn plugin_start(&mut self) {
        // Find X-Plane's dataref once, here, and keep the handle.
        self.elevation_meters = match DataRefDouble::find(ELEVATION_DATAREF) {
            Ok(dataref) => Some(dataref),
            Err(err) => {
                log!("datarefs: couldn't find {ELEVATION_DATAREF}: {err}\n");
                None
            }
        };

        // Create our own dataref, starting at 0.
        self.elevation_feet = match DataRefDouble::create(ELEVATION_FEET_DATAREF, 0.0) {
            Ok(dataref) => Some(dataref),
            Err(err) => {
                log!("datarefs: couldn't create {ELEVATION_FEET_DATAREF}: {err}\n");
                None
            }
        };

        match FlightLoop::create_plugin_fn::<Self>(
            FlightLoopPhase::AfterFlightModel,
            Self::on_flight_loop,
        ) {
            Ok(flight_loop) => {
                flight_loop.schedule_seconds(INTERVAL_SECONDS, true);
                self.flight_loop = Some(flight_loop);
            }
            Err(err) => log!("datarefs: couldn't create the flight loop: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        // Dropping our dataref's handle unregisters it.
        self.flight_loop = None;
        self.elevation_feet = None;
        self.elevation_meters = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

After five seconds in a flight, [`Log.txt`](./Glossary.md#logtxt) has a line like `datarefs: elevation 1250 ft`. To watch the plugin's own dataref change, use a dataref browser plugin such as DataRefTool, and search for `example/datarefs`.

## Typed Handles

```rust,ignore
elevation_meters: Option<DataRefDouble>,
```

`xplm-oxide` has one handle type for each dataref type. The handle you pick must match a type the dataref has:

| Dataref type in `DataRefs.txt` | Handle | `get` returns | `set` takes |
| --- | --- | --- | --- |
| `int` | `DataRefInt` | `i32` | `i32` |
| `float` | `DataRefFloat` | `f32` | `f32` |
| `double` | `DataRefDouble` | `f64` | `f64` |
| `int[n]` | `DataRefIntArray` | `Vec<i32>` | `&[i32]`, plus where to start |
| `float[n]` | `DataRefFloatArray` | `Vec<f32>` | `&[f32]`, plus where to start |
| `byte[n]` | `DataRefByteArray` | `Vec<u8>` | `&[u8]`, plus where to start |

The fields are `Option`s for the same reason as the flight loop. The handles are found in `plugin_start`, after the struct is built. If finding one fails, the field stays `None`, and the rest of the plugin can still work.

## Finding a Dataref

```rust,ignore
self.elevation_meters = match DataRefDouble::find(ELEVATION_DATAREF) {
    Ok(dataref) => Some(dataref),
    Err(err) => {
        log!("datarefs: couldn't find {ELEVATION_DATAREF}: {err}\n");
        None
    }
};
```

`find` returns a `Result`. It fails with a `DataRefFindError`:

- **`NotFound`** means no dataref has that name. Check the spelling against `DataRefs.txt`. A dataref that another plugin creates may not exist yet (see below).
- **`TypeMismatch`** means the dataref exists, but doesn't have the type you asked for, for example `DataRefInt::find` on a `float` dataref. The error gives the types it does have, as X-Plane's bit mask. `DataRefs.txt` is easier to read.
- **`NameContainsNul`** means the name has a NUL byte in it, so it can't be passed to X-Plane.

**Find other plugins' datarefs in `plugin_enable`, not `plugin_start`.** X-Plane's own datarefs exist before any plugin starts, so find them in `plugin_start`. A dataref that another plugin creates may not exist yet when your `plugin_start` runs, because X-Plane doesn't load plugins in a fixed order. The SDK advises creating your own datarefs in `plugin_start`, and finding other plugins' datarefs in `plugin_enable`, or the first time you need them.

## Reading and Writing

```rust,ignore
let feet = elevation_meters.get() / METERS_PER_FOOT;
```

`get` reads the value. It can't fail, so it returns the value itself, not a `Result`.

```rust,ignore
if let Some(elevation_feet) = &self.elevation_feet
    && let Err(err) = elevation_feet.set(feet)
{
    log!("datarefs: couldn't write {ELEVATION_FEET_DATAREF}: {err}\n");
}
```

`set` writes a value. It returns a `Result`, because some datarefs are read-only (`n` in `DataRefs.txt`). Writing one gives `DataRefWriteError::NotWritable`.

**Arrays** are read and written in parts. `get(start_index, count)` reads `count` values from `start_index`, and `set(values, offset)` writes `values` from index `offset`:

```rust,ignore
if let Ok(n1) = DataRefFloatArray::find("sim/flightmodel/engine/ENGN_N1_") {
    // Read two values, starting at index 0: engines 1 and 2.
    let values: Vec<f32> = n1.get(0, 2);
    log!("N1: {values:?}\n");
}
```

Asking for more values than the array has is fine. `get` returns the ones there are.

**Strings** are byte arrays. X-Plane's strings end at the first NUL byte, or at the end of the array:

```rust,ignore
/// `sim/aircraft/view/acf_ICAO` is `byte[40]`.
const ICAO_LEN: usize = 40;

if let Ok(icao) = DataRefByteArray::find("sim/aircraft/view/acf_ICAO") {
    let bytes = icao.get(0, ICAO_LEN);
    // The string ends at the first NUL byte, if there is one.
    let text_bytes = bytes.split(|&b| b == 0).next().unwrap_or_default();
    let text = String::from_utf8_lossy(text_bytes);
    log!("ICAO: {text}\n");
}
```

## Creating a Dataref

```rust,ignore
self.elevation_feet = match DataRefDouble::create(ELEVATION_FEET_DATAREF, 0.0) {
    // ...
};
```

`create` registers a new dataref with X-Plane, with a starting value, and returns a handle to it. Each typed handle has one, such as `DataRefInt::create(name, 0)` or `DataRefFloatArray::create(name, vec![0.0; 8])`. The dataref holds its own value, which you change with `set` like any other.

Once it's created, any plugin can find it by name, read it and write it. So can an aircraft's cockpit, for example to drive an animation.

**Pick a name that's yours.** Start it with something that identifies you or your plugin (`example/datarefs/...` here), never `sim/`, which is X-Plane's. If X-Plane refuses to register it, `create` fails with `DataRefCreateError::RegisterFailed`.

**Dropping the handle unregisters the dataref.** The dataref then becomes [orphaned](./Glossary.md#orphaned-dataref). Other plugins' handles to it still work, but reading it gives `0` (or no values, for an array), and it can't be written. If your plugin is reloaded and creates it again, those handles work again. So keep the handle in the [plugin struct](./Glossary.md#plugin-struct) for as long as the dataref should exist.

A dataref created this way stores a value. For a dataref whose value is worked out each time it's read, or whose writes are checked, see [Datarefs Backed by Closures](./14_Datarefs_Backed_by_Closures.md).

## A Dataref of Any Type

If you don't know a dataref's type, find it with `DataRef::find` instead. It returns a `DataRef` enum, with one variant per type:

```rust,ignore
match DataRef::find("sim/flightmodel/position/elevation") {
    Ok(dataref) => log!("{} is a {:?}\n", dataref.name(), dataref.data_type()),
    Err(err) => log!("not found: {err}\n"),
}
```

Turn it into a typed handle with `try_into_int`, `try_into_double`, and so on. Most plugins don't need this. They know the type from `DataRefs.txt`, and use the typed `find`.
