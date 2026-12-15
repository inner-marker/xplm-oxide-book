// Chapter 18, Navigation. Like `ex10_navigation` in xplm-oxide.
use xplm_oxide::prelude::*;

/// The aircraft's position, in degrees.
const LATITUDE: &str = "sim/flightmodel/position/latitude";
const LONGITUDE: &str = "sim/flightmodel/position/longitude";

#[xplm_plugin(
    name = "Navigation Plugin in Rust",
    signature = "com.example.navigation",
    description = "Logs the nearest airport, the VOR count and the pilot's flight plan.",
    new = NavigationPlugin::new,
)]
pub struct NavigationPlugin {
    latitude: Option<DataRefDouble>,
    longitude: Option<DataRefDouble>,
    /// Runs the searches once, on the first flight loop after the plugin is enabled.
    search_once: Option<FlightLoop>,
}

impl NavigationPlugin {
    fn new() -> Self {
        Self {
            latitude: None,
            longitude: None,
            search_once: None,
        }
    }

    /// The flight loop: search, then stop (returning 0 stops it).
    fn on_flight_loop(&mut self, _since_last: f32, _since_any: f32, _counter: i32) -> f32 {
        self.log_nearest_airport();
        log_vor_count();
        log_flight_plan();
        0.0
    }

    fn log_nearest_airport(&self) {
        let (Some(latitude), Some(longitude)) = (&self.latitude, &self.longitude) else {
            log!("navigation: no aircraft position\n");
            return;
        };
        // With a position, X-Plane gives the nearest navaid of the types asked for.
        let criteria = NavRefCriteria {
            latitude: Some(to_f32(latitude.get())),
            longitude: Some(to_f32(longitude.get())),
            nav_type: NavType::AIRPORT,
            ..NavRefCriteria::default()
        };
        match criteria.find_navaid() {
            Ok(airport) => {
                let info = airport.get_info();
                log!("navigation: nearest airport {} ({})\n", info.id, info.name);
            }
            Err(err) => log!("navigation: no nearest airport: {err}\n"),
        }
    }
}

/// How many VORs the navaid database has.
fn log_vor_count() {
    let count = navaids_of_type(NavType::VOR).count();
    log!("navigation: {count} VORs\n");
}

/// Every entry of the pilot's flight plan (the GPS's enroute plan, or the FMS's active one).
fn log_flight_plan() {
    let plan = FlightPlan::PilotPrimary;
    let count = count_fms_flight_plan_entries(plan);
    log!("navigation: the pilot's flight plan has {count} entries\n");
    for index in 0..count {
        let entry = get_fms_flight_plan_entry_info(plan, index);
        log!(
            "navigation:   {index}: {} ({}) at {} ft\n",
            entry.id,
            entry.nav_type,
            entry.altitude_ft
        );
    }
}

/// Narrow a latitude or longitude to the `f32` the navaid search takes.
///
/// Rust has no conversion from `f64` to `f32` except `as`. An `f32` keeps a latitude or
/// longitude to about a metre, plenty for finding the nearest airport.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the navaid search"
)]
fn to_f32(degrees: f64) -> f32 {
    degrees as f32
}

impl Plugin for NavigationPlugin {
    fn plugin_start(&mut self) {
        match (DataRefDouble::find(LATITUDE), DataRefDouble::find(LONGITUDE)) {
            (Ok(latitude), Ok(longitude)) => {
                self.latitude = Some(latitude);
                self.longitude = Some(longitude);
            }
            (Err(err), _) | (_, Err(err)) => log!("navigation: no aircraft position: {err}\n"),
        }
        match FlightLoop::create_plugin_fn::<Self>(
            FlightLoopPhase::AfterFlightModel,
            Self::on_flight_loop,
        ) {
            Ok(flight_loop) => self.search_once = Some(flight_loop),
            Err(err) => log!("navigation: couldn't create the flight loop: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.search_once = None;
    }

    fn plugin_enable(&mut self) {
        // Not now: during start-up the navaid database may still be loading. The first flight
        // loop runs once a flight is loaded.
        if let Some(flight_loop) = &self.search_once {
            flight_loop.schedule_loops(1, true);
        }
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
