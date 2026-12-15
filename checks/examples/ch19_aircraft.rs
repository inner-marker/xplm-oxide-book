// Chapter 19, Aircraft and Flights. Like part of `ex15_planes` in xplm-oxide.
use std::path::{Path, PathBuf};

use xplm_oxide::prelude::*;

const MENU_NAME: &str = "Aircraft and Flights";

/// Where the new flight starts: Seattle-Tacoma, runway 16L.
const AIRPORT: &str = "KSEA";
const RUNWAY: &str = "16L";

#[xplm_plugin(
    name = "Aircraft Plugin in Rust",
    signature = "com.example.aircraft",
    description = "Logs the aircraft, and starts and changes flights.",
    new = AircraftPlugin::new,
)]
pub struct AircraftPlugin {
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    log_item: Option<MenuItemIndex>,
    new_flight_item: Option<MenuItemIndex>,
    night_item: Option<MenuItemIndex>,
}

impl AircraftPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            log_item: None,
            new_flight_item: None,
            night_item: None,
        }
    }

    /// The menu handler. A menu handler is one of the places X-Plane lets a plugin change the
    /// user's flight.
    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        if item.is_none() {
            return;
        }
        if item == self.log_item {
            log_aircraft();
        } else if item == self.new_flight_item {
            start_new_flight();
        } else if item == self.night_item {
            make_it_night();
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
        let mut add = |name: &str| menu.append_item(name).map_err(|err| err.to_string());
        self.log_item = Some(add("Log the aircraft")?);
        self.new_flight_item = Some(add("New flight at KSEA 16L")?);
        self.night_item = Some(add("Make it night")?);
        self.menu = Some(menu);
        Ok(())
    }
}

/// How many aircraft there are, and each one's model.
fn log_aircraft() {
    let count = count_aircraft();
    log!(
        "aircraft: {} of {} aircraft active; AI controlled by plugin {:?}\n",
        count.active,
        count.total,
        count.controller
    );
    for index in 0..count.active {
        match aircraft_model(index) {
            Some(model) => log!("aircraft: {index}: {}\n", model.file_name),
            None => log!("aircraft: {index}: empty\n"),
        }
    }
}

/// The user's aircraft, as a flight description wants it: its path relative to the X-Plane
/// folder, with `/` between the parts.
fn this_aircraft() -> Option<AircraftSpec> {
    let model = aircraft_model(USER_AIRCRAFT)?;
    let x_plane_folder = PathBuf::from(FilePathUtilities::new().get_system_path());
    let relative = model.path.strip_prefix(&x_plane_folder).ok()?;
    Some(AircraftSpec::new(slash_separated(relative)))
}

fn slash_separated(path: &Path) -> String {
    let parts: Vec<String> = path
        .components()
        .map(|part| part.as_os_str().to_string_lossy().into_owned())
        .collect();
    parts.join("/")
}

/// A new flight in the same aircraft, at the end of the runway, engines running, by day.
fn start_new_flight() {
    let Some(aircraft) = this_aircraft() else {
        log!("aircraft: couldn't work out the aircraft's path\n");
        return;
    };
    let mut flight = Flight::new(
        aircraft,
        FlightStart::Runway {
            airport_id: AIRPORT.to_owned(),
            runway: RUNWAY.to_owned(),
            approach: RunwayApproach::Threshold,
        },
    );
    flight.engines_running = Some(true);
    flight.time = Some(FlightTime::Preset(TimePreset::Day));
    match init_flight(&flight) {
        Ok(()) => log!("aircraft: new flight at {AIRPORT} {RUNWAY}\n"),
        Err(err) => log!("aircraft: X-Plane didn't start the flight: {err}\n"),
    }
}

/// Change the current flight: only the time. Everything else stays as it is.
fn make_it_night() {
    // `FlightUpdate` may gain fields in later versions, so start from the default and set what
    // changes.
    let mut update = FlightUpdate::default();
    update.time = Some(FlightTime::Preset(TimePreset::Night));
    match update_flight(&update) {
        Ok(()) => log!("aircraft: it's night now\n"),
        Err(err) => log!("aircraft: X-Plane didn't change the flight: {err}\n"),
    }
}

impl Plugin for AircraftPlugin {
    fn plugin_start(&mut self) {
        if let Err(err) = self.create_menu() {
            log!("aircraft: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}

    /// X-Plane's messages about the new flight. They're sent while `init_flight` runs, and arrive
    /// here just after the menu handler returns.
    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        if let Some(message) = XPLMMessage::from_raw(msg.message, msg.as_ptr()) {
            log!("aircraft: X-Plane says {message:?}\n");
        }
    }
}
