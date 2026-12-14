// Chapter 4, Datarefs. Like `ex3_flight_loop_with_datarefs` in xplm-oxide.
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
