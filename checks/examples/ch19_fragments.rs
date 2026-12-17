// Chapter 19, Aircraft and Flights: the fragments, checked here. Not a whole program in the book.
use std::path::{Path, PathBuf};

use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 19 fragments",
    signature = "com.example.ch19-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    /// Our access to the AI aircraft, while we have it.
    planes: Option<PlanesAccess>,
}

/// Seattle-Tacoma's position, in degrees, and a height above it.
const KSEA_LAT: f64 = 47.449;
const KSEA_LON: f64 = -122.309;
const AIR_START_ELEVATION_M: f64 = 900.0;
/// X-Plane's Cessna 172, relative to the X-Plane folder.
const CESSNA: &str = "Aircraft/Laminar Research/Cessna 172 SP/Cessna_172SP.acf";
/// The slung load's weight, in kilograms: under most aircraft's maximum, which X-Plane caps it at.
const SLUNG_WEIGHT_KG: f64 = 50.0;

fn move_the_user() {
    // To an airport, by its ID. X-Plane doesn't report an ID it doesn't know.
    if let Err(err) = place_user_at_airport("KSEA") {
        log!("aircraft: {err}\n");
    }
    // Or in the air: 900 m up, heading south (180° true) at 60 m/s.
    place_user_at_location(KSEA_LAT, KSEA_LON, 900.0, 180.0, 60.0);
}

fn change_aircraft() {
    // A full path to the `.acf` file, unlike a flight description's.
    let x_plane_folder = PathBuf::from(FilePathUtilities::new().get_system_path());
    let acf = x_plane_folder
        .join("Aircraft")
        .join("Laminar Research")
        .join("Cessna 172 SP")
        .join("Cessna_172SP.acf");
    if let Err(err) = set_users_aircraft(&acf) {
        log!("aircraft: {err}\n");
    }
}

fn air_start(aircraft: AircraftSpec) -> Result<(), InitFlightError> {
    let mut flight = Flight::new(
        aircraft,
        FlightStart::AirLatLon {
            latitude: KSEA_LAT,
            longitude: KSEA_LON,
            elevation_m_msl: AIR_START_ELEVATION_M,
            heading_true: 180.0,
            speed: AirStartSpeed::NormalApproach,
            pitch_degrees: None,
        },
    );
    flight.time = Some(FlightTime::Local {
        day_of_year: 172,
        hours: 18.5,
    });
    flight.weather = Some(FlightWeather::Real);
    let mut failures = Failures::new(true);
    failures.failures.push(Failure::new(
        "fuel_water",
        FailureMode::ExactTimeHours(0.25),
    ));
    flight.failures = Some(failures);
    init_flight(&flight)
}

/// The Cessna in its last livery. Livery 0 is the default, and the folders are 1 onwards, so
/// the last folder's number is the length of the list.
fn last_livery() -> Result<AircraftSpec, String> {
    let names = liveries(CESSNA).map_err(|err| err.to_string())?;
    for (number, name) in (1..).zip(&names) {
        log!("aircraft: livery {number}: {name}\n");
    }
    let last = u32::try_from(names.len()).map_err(|err| err.to_string())?;
    Ok(AircraftSpec::new(CESSNA).with_livery_index(last))
}

/// Hang X-Plane's checkered cube under the aircraft. X-Plane needs the payload and fuel lists
/// in any weight change, so pass the current ones.
fn hang_a_load(payload_kg: Vec<f64>, fuel_tank_kg: Vec<f64>) -> Result<(), InitFlightError> {
    let mut weight = FlightWeight::new(payload_kg, fuel_tank_kg);
    weight.slung_weight_kg = Some(SLUNG_WEIGHT_KG);
    let mut update = FlightUpdate::default();
    update.weight = Some(weight);
    update_flight(&update)
}

fn check_first(flight: &Flight) {
    // The JSON X-Plane would get, or the first field that's wrong.
    match flight.to_json() {
        Ok(json) => log!("aircraft: {json}\n"),
        Err(err) => log!("aircraft: {err}\n"),
    }
}

fn raw_json() -> Result<(), InitFlightError> {
    init_flight_json(
        r#"{"aircraft": {"path": "Aircraft/Laminar Research/Cessna 172 SP/Cessna_172SP.acf"},
            "ramp_start": {"airport_id": "KPDX", "ramp": "A1"}}"#,
    )
}

impl MyPlugin {
    /// Take the AI aircraft, and load a model into the first AI slot.
    fn take_ai_aircraft(&mut self, acf: &Path) {
        // An empty list: loading models through `acquire` doesn't work in X-Plane 12.4.4.
        let planes = match PlanesAccess::acquire(&[]) {
            Ok(planes) => planes,
            Err(err) => {
                log!("aircraft: no access to the AI aircraft: {err}\n");
                return;
            }
        };
        planes.set_active_aircraft_count(2);
        if let Err(err) = planes.set_aircraft_model(1, acf) {
            log!("aircraft: {err}\n");
        }
        self.planes = Some(planes);
    }

    /// Another plugin wants the AI aircraft: let go.
    fn on_message(&mut self, msg: &PluginMessage) {
        if let Some(XPLMMessage::ReleasePlanes) = XPLMMessage::from_raw(msg.message, msg.as_ptr())
        {
            self.planes = None;
        }
    }
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {}

    fn plugin_stop(&mut self) {
        self.planes = None;
    }

    fn plugin_enable(&mut self) {
        move_the_user();
        change_aircraft();
        let aircraft = AircraftSpec::new(CESSNA);
        let flight = Flight::new(
            aircraft.clone(),
            FlightStart::Ramp {
                airport_id: "KPDX".to_owned(),
                ramp: "A1".to_owned(),
            },
        );
        check_first(&flight);
        for result in [air_start(aircraft), raw_json()] {
            if let Err(err) = result {
                log!("aircraft: {err}\n");
            }
        }
        match last_livery() {
            Ok(aircraft) => log!("aircraft: {aircraft:?}\n"),
            Err(err) => log!("aircraft: {err}\n"),
        }
        if let Err(err) = hang_a_load(vec![80.0], vec![50.0, 50.0]) {
            log!("aircraft: {err}\n");
        }
        self.take_ai_aircraft(Path::new("/X-Plane 12/Aircraft/Some.acf"));
    }

    fn plugin_disable(&mut self) {}

    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        self.on_message(&msg);
    }
}
