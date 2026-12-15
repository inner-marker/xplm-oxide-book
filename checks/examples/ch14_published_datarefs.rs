// Chapter 14, Datarefs Backed by Closures. Like `ex20_closure_datarefs` in xplm-oxide, smaller.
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
