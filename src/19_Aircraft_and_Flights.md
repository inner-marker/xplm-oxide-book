# Aircraft and Flights

This chapter shows how to work with the aircraft in the sim, the user's and the AI aircraft around it. A plugin can read which aircraft are loaded, move the user's aircraft, and change it. It can start a whole new flight from a description (where, when, the weather, failures and more), and take control of the AI aircraft.

Reading, moving and changing the aircraft, and the AI aircraft, work on any X-Plane 12. Starting and changing flights from a description (`Flight`, `init_flight`, `update_flight`) needs X-Plane 12.4.0 (XPLM 4.3, the `xplm430` [feature](./Glossary.md#cargo-feature), on by default). The library's matching example is [`ex15_planes`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex15_planes.rs), which tries nearly everything.

## The Code

```rust,no_run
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
```

**Plugins → Aircraft and Flights** has three items:

- **Log the aircraft** writes a line to [`Log.txt`](./Glossary.md#logtxt) for each active aircraft, such as `aircraft: 0: Cessna_172SP.acf`.
- **New flight at KSEA 16L** ends your flight and starts a new one in the same aircraft, at the end of runway 16L at Seattle-Tacoma, by day, engines running. `Log.txt` then shows X-Plane's [messages](./Glossary.md#message) about it, such as `aircraft: X-Plane says PlaneLoaded(0)`.
- **Make it night** changes the time of the current flight, and nothing else.

## Where You May Change the Flight

X-Plane lets a plugin change or move the user's aircraft only from these places:

- A [command](./Glossary.md#command) [handler](./Glossary.md#handler).
- A menu handler, as here.
- A UI handler (a key or mouse [callback](./Glossary.md#callback)).
- A [flight loop](./Glossary.md#flight-loop) in the before-flight-model phase (`FlightLoopPhase::BeforeFlightModel`).

**Don't change the flight from anywhere else,** such as a flight loop after the [flight model](./Glossary.md#flight-model), a [dataref](./Glossary.md#dataref)'s read or write [closure](./Glossary.md#closure), or a draw callback. This covers `init_flight`, `update_flight`, `set_users_aircraft`, `place_user_at_airport` and `place_user_at_location`, and loading a situation or replay (see [Utilities](./6_Utilities.md#situations-and-replays)). The SDK says to use a before-flight-model flight loop for them, never an after-flight-model one. The library documents the rule but doesn't refuse a call that breaks it, so following it is up to you.

## Messages during the Call

Starting a flight or loading an aircraft makes X-Plane send its messages about it (such as "plane loaded") **during** the call, before it returns. The library saw 8 for one aircraft change. The menu handler is still running then, so the [plugin struct](./Glossary.md#plugin-struct) is busy, and `plugin_receive_message` can't run yet.

The library keeps X-Plane's messages and delivers them **just after** the handler returns, in order ([Messages That Arrive While the Plugin Is Busy](./7_Plugin_State_and_Messages.md#messages-that-arrive-while-the-plugin-is-busy)). That's why the sample's `X-Plane says` lines come after `new flight at KSEA 16L`.

## The Aircraft

```rust,ignore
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
```

- `count_aircraft()` gives an `AircraftCount`. It says how many aircraft X-Plane has room for (`total`) and how many are flying (`active`), both counting the user's. It also says which plugin, if any, controls the AI aircraft (`controller`).
- `aircraft_model(index)` gives an `AircraftModel`, the aircraft's `.acf` file, with `file_name` and its full `path`. Index 0 (`USER_AIRCRAFT`) is the user's, and the AI aircraft are 1, 2 and so on. `None` means the slot is empty.

## Starting a New Flight

```rust,ignore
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
```

A `Flight` describes a whole new flight. `Flight::new(aircraft, start)` takes the two things every flight needs. Everything else is an `Option` or a list that X-Plane fills in when it's empty:

| Field | Sets | Default |
| --- | --- | --- |
| `aircraft` | An `AircraftSpec`, the `.acf` path, and optionally a livery, by name (`with_livery`) or number (`with_livery_index`). | (required) |
| `start` | A `FlightStart`, saying where. | (required) |
| `engines_running` | Whether every engine starts running. | Off |
| `start_with_running_engines` | Whether the flight starts with the engines running. | X-Plane's |
| `time` | A `FlightTime`. It's the computer's clock (`System`), local or GMT time on a day of the year, or a `TimePreset` (`Day`, `Sunset`, `Evening`, `Night`). | X-Plane's |
| `weather` | A `FlightWeather`, either real weather (`Real`, or `RealAt` a chosen clock) or a `WeatherScenario`. | X-Plane's |
| `weight` | A `FlightWeight`, the payload and fuel per tank, in kg, and optionally a slung load. | The aircraft's |
| `failures` | `Failures`, the systems that fail, and when. | X-Plane's |
| `weapons`, `ai_aircraft`, `incursion` | Weapons to load, AI aircraft to add, and an aircraft crossing the runway. | None added |

`FlightStart` is where the flight begins. It's exactly one of these:

| `FlightStart` | Where |
| --- | --- |
| `Runway { airport_id, runway, approach }` | On a runway, at the threshold, on final (`RunwayApproach::Final`), or towed (gliders). |
| `Ramp { airport_id, ramp }` | At a named ramp start. |
| `GroundLatLon { … }` | On the ground at a position. |
| `AirLatLon { … }` | In the air at a position, height and speed. |
| `Boat { … }` | On a boat, such as the carrier. |

`init_flight(&flight)` ends the current flight and starts the new one. The types can't express most mistakes (a flight can't have two starts), and the library checks the rest before calling X-Plane. It fails with an `InitFlightError`:

- `Flight(FlightError)` means the library refused the description, and X-Plane wasn't called. A value is out of range or empty, a field needs another one set too, two fields can't be used together, or a livery number is past the end (see [Liveries](#liveries)). The error names the field (`start.latitude`, say).
- `XPlane(InitResult)` means X-Plane refused it, with `MissingAirport`, `MissingRunway`, `MissingRamp`, `MissingAircraft`, `MissingLivery` or `Invalid`. The current flight carries on.

**`FlightError` is marked `#[non_exhaustive]`,** so a `match` on it needs a `_` arm. Later versions of the library may add variants.

**`start_with_running_engines` and `engines_running` did the same thing** in every case the library tried, so the sample uses `engines_running`. `start_with_running_engines` works only in a new flight. X-Plane ignores it in an update, so `FlightUpdate` doesn't have it.

### The Aircraft's Path

**A flight description takes the `.acf` path relative to the X-Plane folder, with `/` between the parts** (`Aircraft/Laminar Research/Cessna 172 SP/Cessna_172SP.acf`). `aircraft_model` gives a full path. So the sample's `this_aircraft` takes the X-Plane folder off the front (`FilePathUtilities::new().get_system_path()`, then `strip_prefix`). It joins the rest with `/`, whatever the operating system uses.

`set_users_aircraft` is the other way around. It takes a **full** path.

### Liveries

An aircraft's liveries are the folders in its `liveries` folder, next to the `.acf` file. `AircraftSpec` picks one either way:

- `with_livery(name)` takes a folder name (`Livery::Name`).
- `with_livery_index(number)` takes X-Plane's number for it (`Livery::Index`). Livery 0 is the aircraft's default livery, and the folders are 1 onwards.

`liveries(aircraft_path)` lists the folder names in X-Plane's order, so the list's first entry is livery 1. It takes the same relative path as `AircraftSpec`. An empty folder still counts. An aircraft without a `liveries` folder has only livery 0. If the folder can't be read, it's a `LiveryError`.

```rust,ignore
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
```

**X-Plane quietly gives the default livery for a number past the end.** So `init_flight` and `update_flight` count the folders again when you send the flight, and refuse a number that no longer exists with `FlightError::LiveryIndex`. That catches a folder deleted after you listed them. If the folder can't be read then, it's `FlightError::Liveries`.

The number is sent as `livery_index`, a key that Laminar's page doesn't list ([SDK discrepancy 21](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#21-the-flight-json-page-and-x-planes-parser-disagree)). X-Plane 12.4.4 reads it, and orders the folders alphabetically. If you give both a name and a number in raw JSON, the number wins.

### A Fuller Flight

```rust,ignore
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
```

This one starts 900 m above Seattle-Tacoma, heading south at the aircraft's normal approach speed. It's 6:30 pm local time on day 172 (late June), in real weather, with water in the fuel after 15 minutes. `AirStartSpeed` is a speed in meters per second or one of the aircraft's own (`ShortFieldApproach`, `NormalApproach`, `Cruise`).

`FlightWeather::Real` doesn't say which date the real weather is for. `FlightWeather::RealAt` does: `RealWeatherClock::SimClock` gives the weather for the sim's date and time, and `RealWeatherClock::RealWorld` the weather now.

**Failure names** are X-Plane's names for its systems, usually the failure dataref's name without `sim/operation/failures/rel_` (`fuel_water` for `rel_fuel_water`). X-Plane **ignores a name it doesn't know**, without refusing the flight, so check the failure dataref afterwards.

## Changing the Current Flight

```rust,ignore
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
```

A `FlightUpdate` changes the current flight without restarting it. It can change the weight, engines, time, weather, failures, weapons, AI aircraft or an incursion. Every field is optional, and `None` (or an empty list) leaves it as it is. The aircraft and the start can't be changed this way, so start a new flight instead.

`FlightUpdate`, `Flight`, `FlightWeight` and `AircraftSpec` are marked `#[non_exhaustive]`, because later versions of the library may add fields. So you can't write one with struct syntax (`FlightUpdate { time: …, ..FlightUpdate::default() }`). Start from `FlightUpdate::default()`, `Flight::new`, `FlightWeight::new` or `AircraftSpec::new`, and set fields, as the sample does.

### Weight and Slung Loads

`FlightWeight::new(payload_kg, fuel_tank_kg)` takes the kilograms at each payload station and in each fuel tank. **X-Plane needs both lists in an update too,** even to change only another weight field. So send the current ones with the change.

Instead of one weight per station, `payload_total_kg` gives the whole payload, in kilograms, and X-Plane spreads it over the stations itself. With it, the station list may be empty. `payload_cg_offset_m` moves the center of gravity, in meters, positive aft, and needs `payload_total_kg`. **The CG moves much less than you ask,** because X-Plane can only move the payload between stations. In a Cessna 172 with 150 kg, +0.3 m moved it 0.074 m aft, and −0.3 m did nothing.

A slung load hangs under the aircraft on a cable. `slung_load` takes an object and its weight (`SlungLoad::new(obj_path, weight_kg)`, the path relative to the X-Plane folder). `slung_weight_kg` takes only a weight, and X-Plane hangs its own red and white checkered cube. You can't set both.

```rust,ignore
/// Hang X-Plane's checkered cube under the aircraft. X-Plane needs the payload and fuel lists
/// in any weight change, so pass the current ones.
fn hang_a_load(payload_kg: Vec<f64>, fuel_tank_kg: Vec<f64>) -> Result<(), InitFlightError> {
    let mut weight = FlightWeight::new(payload_kg, fuel_tank_kg);
    weight.slung_weight_kg = Some(SLUNG_WEIGHT_KG);
    let mut update = FlightUpdate::default();
    update.weight = Some(weight);
    update_flight(&update)
}
```

**The aircraft must have a slung load set up in Plane Maker,** or nothing hangs. X-Plane accepts the flight without an error. In Plane Maker's Weight & Balance, the jettisonable load is marked SLUNG, with a maximum weight, an attach point and a cable length. None of the default aircraft the library tried had one.

**X-Plane caps the weight at the aircraft's maximum** without an error. A 200 kg load on an aircraft set up for 200 lb weighed 90.7 kg.

**A slung load stays.** A new flight started with the previous flight's load still hanging. A slung weight sent after that hung the cube, and the old load stayed too. So don't expect a new flight to clear one.

`payload_total_kg`, `payload_cg_offset_m` and `slung_weight_kg` are sent as keys that Laminar's page doesn't list. X-Plane 12.4.4 reads them.

## Checking a Flight, and Raw JSON

X-Plane reads flights as JSON, in Laminar's [flight initialization format](https://developer.x-plane.com/article/flight-initialization-api/). `to_json()` gives what the library would send, or the first field that's wrong:

```rust,ignore
fn check_first(flight: &Flight) {
    // The JSON X-Plane would get, or the first field that's wrong.
    match flight.to_json() {
        Ok(json) => log!("aircraft: {json}\n"),
        Err(err) => log!("aircraft: {err}\n"),
    }
}
```

For a key the types don't cover, `init_flight_json` and `update_flight_json` send JSON of your own, unchecked:

```rust,ignore
fn raw_json() -> Result<(), InitFlightError> {
    init_flight_json(
        r#"{"aircraft": {"path": "Aircraft/Laminar Research/Cessna 172 SP/Cessna_172SP.acf"},
            "ramp_start": {"airport_id": "KPDX", "ramp": "A1"}}"#,
    )
}
```

**X-Plane and Laminar's page disagree** in places ([SDK discrepancy 21](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#21-the-flight-json-page-and-x-planes-parser-disagree)). Some keys X-Plane reads have other names than the page says, and X-Plane refuses some combinations the page allows. X-Plane also reads keys the page doesn't list. The typed `Flight` uses the names X-Plane 12.4.4 reads, and covers the unlisted keys that worked there: the livery number, real weather's clock, the payload total and CG offset, the slung weight and `start_with_running_engines`. With raw JSON, you're on your own. X-Plane may also ignore a key it doesn't know, without saying so.

## Moving and Changing the Aircraft

These work on any X-Plane 12, from the same places as `init_flight`:

```rust,ignore
fn move_the_user() {
    // To an airport, by its ID. X-Plane doesn't report an ID it doesn't know.
    if let Err(err) = place_user_at_airport("KSEA") {
        log!("aircraft: {err}\n");
    }
    // Or in the air: 900 m up, heading south (180° true) at 60 m/s.
    place_user_at_location(KSEA_LAT, KSEA_LON, 900.0, 180.0, 60.0);
}
```

- `place_user_at_airport(id)` puts the user at an airport. X-Plane doesn't report an ID it doesn't know.
- `place_user_at_location(latitude, longitude, elevation_m_msl, heading_true, speed_m_per_s)` puts the user in the air, once X-Plane has loaded the scenery there. As with an air start from X-Plane's menus, the engines are running.

```rust,ignore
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
```

`set_users_aircraft(path)` loads another aircraft for the user, from a **full** path to its `.acf`, and puts it on the first runway of the nearest airport. Folder names vary between X-Plane versions and installs, so check yours. For control over where and when, use `init_flight` instead.

## AI Aircraft

The AI aircraft are the other aircraft X-Plane flies. A plugin can take them over, to load models of its own and fly them itself (for multiplayer or traffic, say). Only one plugin has them at a time.

```rust,ignore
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
```

- `PlanesAccess::acquire(models)` takes exclusive access, or fails with `AcquireError::Unavailable` if another plugin has it. `PlanesAccess` is a [handle](./Glossary.md#handle), and **dropping it gives access back.**
- With access, you can call `set_active_aircraft_count(count)` (counting the user's), `set_aircraft_model(index, path)` and `disable_ai(index)`. `set_aircraft_model` takes a full `.acf` path, and refuses slot 0, which is the user's.
- `acquire_or_wait(models, closure)` is like `acquire`, but if another plugin has access, the closure runs once when it lets go. Then call `acquire` again.

**Pass an empty list to `acquire`.** It can ask X-Plane to load models, but in X-Plane 12.4.4 it loaded none of them, whether as entry 0 or entry 1 ([SDK discrepancy 15](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#15-xplmacquireplanes-ignores-its-model-list)). Load models with `set_aircraft_model` instead, which works.

**Give access back when asked.** When another plugin wants the AI aircraft, X-Plane sends you a `ReleasePlanes` message. Traffic should let go. A network with real pilots may decide not to:

```rust,ignore
fn on_message(&mut self, msg: &PluginMessage) {
    if let Some(XPLMMessage::ReleasePlanes) = XPLMMessage::from_raw(msg.message, msg.as_ptr())
    {
        self.planes = None;
    }
}
```

X-Plane also takes access back if your plugin is disabled.

<div class="warning">

`disable_ai` once froze X-Plane 12.4.4. It was called on an AI aircraft loaded in the air seconds before. On the ground it worked every time, and the freeze hasn't been reproduced ([SDK discrepancy 18](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#18-x-plane-froze-after-xplmdisableaiforplane)). Until it's understood, avoid calling `disable_ai` on an aircraft that was just loaded in the air.

</div>

## What Hasn't Been Tried

`ex15_planes` has been run in X-Plane 12.4.4 on macOS, with every item in its menus. Some parts of a `Flight` had no visible effect there. Of the incursion steps, only arming did anything. The livery order hasn't been checked with folder names that have capitals or digits, which may sort differently. Taking a slung load off hasn't been tried. This chapter's sample and fragments have been compiled, not run.
