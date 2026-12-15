// Chapter 20, Weather. Like `ex16_weather` in xplm-oxide.
use xplm_oxide::prelude::*;

const MENU_NAME: &str = "Weather";

/// What a menu item asks the flight loop to do.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    LogWeatherHere,
    LogNearestMetar,
    StormHere,
    EraseStorm,
}

/// The menu, in order: each item's name and action.
const MENU: [(&str, Action); 4] = [
    ("Log weather here", Action::LogWeatherHere),
    ("Log nearest METAR", Action::LogNearestMetar),
    ("Storm here", Action::StormHere),
    ("Erase storm", Action::EraseStorm),
];

/// Add to this plugin's earlier reports, and change the weather now, not at X-Plane's next
/// recalculation (in a minute or two), so the result shows straight away.
const NOW: WeatherUpdateMode = WeatherUpdateMode {
    incremental: true,
    immediately: true,
};

/// The storm: 2 km visibility, heavy rain, and a gusty south-westerly wind at 1500 m.
const STORM_VISIBILITY_M: f32 = 2_000.0;
const STORM_RAIN: f32 = 0.8;
const STORM_WIND_ALTITUDE_M: f32 = 1_500.0;
const STORM_WIND_FROM: f32 = 225.0;
const STORM_WIND_M_PER_S: f32 = 20.0;
const STORM_GUSTS_M_PER_S: f32 = 30.0;

#[xplm_plugin(
    name = "Weather Plugin in Rust",
    signature = "com.example.weather",
    description = "Reads the weather and METARs, and sets and erases a storm.",
    new = WeatherPlugin::new,
)]
pub struct WeatherPlugin {
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// Each menu item's index and action.
    items: Vec<(MenuItemIndex, Action)>,
    /// The before-flight-model flight loop that does the actions.
    flight_loop: Option<FlightLoop>,
    /// The action waiting for the flight loop.
    pending: Option<Action>,
    /// Where the storm was set, so it can be erased at exactly the same place.
    storm_at: Option<(f64, f64)>,
}

impl WeatherPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            items: Vec::new(),
            flight_loop: None,
            pending: None,
            storm_at: None,
        }
    }

    /// The menu handler: note what to do, and run the flight loop on the next frame.
    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        let action = self
            .items
            .iter()
            .find(|(index, _)| Some(*index) == item)
            .map(|&(_, action)| action);
        if let (Some(action), Some(flight_loop)) = (action, &self.flight_loop) {
            self.pending = Some(action);
            flight_loop.schedule_loops(1, true);
        }
    }

    /// The flight loop, before the flight model: do the waiting action, then stop until the
    /// menu schedules it again.
    fn on_flight_loop(&mut self, _since_last: f32, _since_any: f32, _counter: i32) -> f32 {
        if let Some(action) = self.pending.take() {
            self.run(action);
        }
        0.0
    }

    fn run(&mut self, action: Action) {
        let Some((latitude, longitude, elevation)) = aircraft_position() else {
            log!("weather: couldn't read the aircraft's position\n");
            return;
        };
        match action {
            Action::LogWeatherHere => {
                log_weather(&weather_at_location(latitude, longitude, elevation));
            }
            Action::LogNearestMetar => log_nearest_metar(latitude, longitude),
            Action::StormHere => {
                update_weather(NOW, |batch| {
                    batch.set_at_location(latitude, longitude, elevation, &storm());
                });
                log!("weather: storm set at {latitude:.3}, {longitude:.3}\n");
                self.storm_at = Some((latitude, longitude));
            }
            Action::EraseStorm => {
                let Some((latitude, longitude)) = self.storm_at.take() else {
                    log!("weather: no storm to erase\n");
                    return;
                };
                // Exactly the coordinates it was set with.
                update_weather(NOW, |batch| batch.erase_at_location(latitude, longitude));
                log!("weather: storm erased\n");
            }
        }
    }

    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, MENU_NAME).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));
        let mut menu = Menu::create_with_plugin_handler::<Self>(
            MENU_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        )
        .map_err(|err| err.to_string())?;
        for (name, action) in MENU {
            let index = menu.append_item(name).map_err(|err| err.to_string())?;
            self.items.push((index, action));
        }
        self.menu = Some(menu);
        Ok(())
    }
}

/// The main numbers of the weather at a point, and its wind layers.
fn log_weather(weather: &WeatherAtLocation) {
    let info = &weather.info;
    log!(
        "weather: {:?} C, dewpoint {:?} C; visibility {} m; wind {} m/s from {}; \
         from a METAR: {}\n",
        info.temperature_c,
        info.dewpoint_c,
        info.visibility_m,
        info.wind_speed_m_per_s,
        info.wind_direction_true,
        weather.detailed
    );
    for layer in info.wind_layers.iter().flatten() {
        log!(
            "weather:   at {} m: {} m/s from {}\n",
            layer.altitude_msl_m,
            layer.speed_m_per_s,
            layer.direction_true
        );
    }
}

/// The last METAR X-Plane downloaded for the nearest airport.
fn log_nearest_metar(latitude: f64, longitude: f64) {
    let criteria = NavRefCriteria {
        latitude: Some(to_f32(latitude)),
        longitude: Some(to_f32(longitude)),
        nav_type: NavType::AIRPORT,
        ..NavRefCriteria::default()
    };
    let airport = match criteria.find_navaid() {
        Ok(navaid) => navaid.get_info().id,
        Err(err) => {
            log!("weather: no airport nearby: {err}\n");
            return;
        }
    };
    match metar_for_airport(&airport) {
        Ok(Some(metar)) => log!("weather: {metar}\n"),
        Ok(None) => log!("weather: no METAR for {airport} (is real weather on?)\n"),
        Err(err) => log!("weather: {err}\n"),
    }
}

/// The storm's weather. Fields left at the default aren't given: X-Plane works them out.
fn storm() -> WeatherInfo {
    let mut storm = WeatherInfo {
        visibility_m: STORM_VISIBILITY_M,
        precipitation_ratio: STORM_RAIN,
        ..WeatherInfo::default()
    };
    if let Some(layer) = storm.wind_layers.first_mut() {
        *layer = Some(WindLayer {
            altitude_msl_m: STORM_WIND_ALTITUDE_M,
            speed_m_per_s: STORM_WIND_M_PER_S,
            direction_true: STORM_WIND_FROM,
            gust_speed_m_per_s: STORM_GUSTS_M_PER_S,
            // The direction varies 10° either way, with moderate turbulence (0 to 1).
            shear_degrees: 20.0,
            turbulence: 0.5,
        });
    }
    storm
}

/// The aircraft's latitude and longitude (degrees) and elevation (metres above sea level).
fn aircraft_position() -> Option<(f64, f64, f64)> {
    let read = |name: &str| DataRefDouble::find(name).ok().map(|dataref| dataref.get());
    Some((
        read("sim/flightmodel/position/latitude")?,
        read("sim/flightmodel/position/longitude")?,
        read("sim/flightmodel/position/elevation")?,
    ))
}

/// Narrow a latitude or longitude to the `f32` the navaid search takes (see chapter 18).
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the navaid search"
)]
fn to_f32(degrees: f64) -> f32 {
    degrees as f32
}

impl Plugin for WeatherPlugin {
    fn plugin_start(&mut self) {
        // The SDK wants weather calls made from a flight loop before the flight model.
        match FlightLoop::create_plugin_fn::<Self>(
            FlightLoopPhase::BeforeFlightModel,
            Self::on_flight_loop,
        ) {
            Ok(flight_loop) => self.flight_loop = Some(flight_loop),
            Err(err) => log!("weather: couldn't create the flight loop: {err}\n"),
        }
        if let Err(err) = self.create_menu() {
            log!("weather: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
        self.flight_loop = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
