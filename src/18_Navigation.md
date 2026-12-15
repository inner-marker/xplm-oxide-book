# Navigation

X-Plane has a database of navaids, such as airports, VORs, NDBs, ILS parts and fixes. Its GPS and FMS use the same database. A plugin can search it, and read and change the flight plans in the aircraft's GPS or FMS.

Searching works on any X-Plane 12. The flight plan calls need X-Plane 12.1.0 (XPLM 4.1, the `xplm410` [feature](./Glossary.md#cargo-feature), on by default). The library's matching example is [`ex10_navigation`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex10_navigation.rs).

## The Code

```rust,no_run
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
/// longitude to about a meter, plenty for finding the nearest airport.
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
        // Not now: during startup the navaid database may still be loading. The first flight
        // loop runs once a flight is loaded.
        if let Some(flight_loop) = &self.search_once {
            flight_loop.schedule_loops(1, true);
        }
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

Once a flight is loaded, [`Log.txt`](./Glossary.md#logtxt) has lines like these (yours depend on where you are and what's in the GPS):

```text
navigation: nearest airport KSEA (Seattle Tacoma Intl)
navigation: 3214 VORs
navigation: the pilot's flight plan has 0 entries
```

To search again, for example after entering a flight plan, disable and enable the plugin in [Plugin Admin](./Glossary.md#plugin-admin).

## Wait Until the Database Has Loaded

**Don't search during startup.** X-Plane loads the navaid database in the background while it starts, and enables plugins before it's done. A search then finds nothing. Worse, in X-Plane 12.4.4, a search *by type* made that early leaves the type searches empty **for the rest of the session, for every plugin** ([SDK discrepancy 17](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#17-a-navaid-type-search-during-start-up-stays-empty)). The searches by type are `navaids_of_type`, `find_first_navaid_of_type` and `find_last_navaid_of_type`. Searches by name, ident or position recover once the load is done.

So the sample searches from its first [flight loop](./Glossary.md#flight-loop), which X-Plane runs only once a flight is loaded. `plugin_enable` schedules it for the next loop (`schedule_loops(1, true)`), and it returns `0.0` to run only once. A menu or [command](./Glossary.md#command) [handler](./Glossary.md#handler), or X-Plane's "plane loaded" [message](./Glossary.md#message), are also safe places.

## Navaids

A navaid is found as a `NavRef`, a reference into the database. `get_info()` gives its `NavaidInfo`, with these fields:

| Field | Meaning |
| --- | --- |
| `id`, `name` | Its ident (`KSEA`, `SEA`) and name. |
| `nav_type` | Its `NavType` (below). |
| `latitude`, `longitude` | Where it is, in degrees. |
| `height` | Its elevation. The [SDK](./Glossary.md#sdk) doesn't give the unit, and the library believes it's meters. |
| `frequency` | Its frequency, or zero for airports and fixes (see below). |
| `heading` | For navaids with a direction, such as a localizer. The SDK doesn't say whether it's true or magnetic. |
| `in_loaded_dsf_region` | Whether it's in the scenery X-Plane has loaded around the aircraft. |

`NavType` is a set of flags, which are `AIRPORT`, `NDB`, `VOR`, `ILS`, `LOCALIZER`, `GLIDE_SLOPE`, the three marker beacons, `FIX`, `DME`, `TACAN`, and `LAT_LON` (a point entered in the FMS, not in the database). A navaid can have more than one, such as a VORTAC (`VOR | DME | TACAN`). Its `Display` gives a readable name.

## Searching

```rust,ignore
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
```

`NavRefCriteria` describes the navaid you want. Set the fields you care about and leave the rest at their defaults:

| Field | Finds |
| --- | --- |
| `name_fragment` | Navaids whose name contains it (`"Chicago"`). |
| `ident_fragment` | Navaids whose ident contains it (`"OR"` for `ORD`). |
| `latitude` and `longitude` | The **nearest** matching navaid to that point. |
| `frequency` | Navaids on that frequency, in `nav.dat` units. That's kHz for an NDB, and hundredths of a MHz otherwise (`11030` for 110.30 MHz). |
| `nav_type` | Only these types. Several can be combined. |

`find_navaid()` gives the first match, or `NavRefError::NotFound`.

**The search takes `f32` degrees, but the position datarefs are `f64`.** As in [Camera](./17_Camera.md#placing-the-camera-near-the-aircraft), narrowing takes an `as` conversion. The sample does it in one small helper, `to_f32`, marked with `#[expect]` and a comment saying why. An `f32` keeps a latitude to about a meter, plenty to find the nearest airport.

By ident, with the navaid's frequency:

```rust,ignore
fn by_ident() {
    // The VOR whose ident starts with "SEA".
    let criteria = NavRefCriteria {
        ident_fragment: Some("SEA".to_string()),
        nav_type: NavType::VOR,
        ..NavRefCriteria::default()
    };
    match criteria.find_navaid() {
        Ok(vor) => {
            let info = vor.get_info();
            let mhz = info.frequency.get::<megahertz>();
            log!("navigation: {} {} on {mhz:.2} MHz\n", info.id, info.name);
        }
        Err(err) => log!("navigation: no such VOR: {err}\n"),
    }
}
```

**Frequencies are `uom` quantities.** `info.frequency` is a `Frequency` from the [`uom`](https://docs.rs/uom) units crate, so you choose the unit when you read it, with `get::<megahertz>()` or `get::<kilohertz>()`. `xplm-oxide` doesn't re-export `uom`. To name the units, add `uom` to your `Cargo.toml` at the same version as `xplm-oxide`'s (`uom = "0.38"` now), and `use uom::si::frequency::megahertz;`.

## Going through the Database

```rust,ignore
fn log_vor_count() {
    let count = navaids_of_type(NavType::VOR).count();
    log!("navigation: {count} VORs\n");
}
```

- `navaids_of_type(nav_type)` iterates over every navaid of **one** type (a single flag). Navaids of a type sit together in the database. `find_first_navaid_of_type` and `find_last_navaid_of_type` give the ends of that run.
- `navaids()` iterates over the whole database. `get_first_navaid()` and `get_next_navaid(navaid)` do it one at a time.

```rust,ignore
fn walk_the_database() {
    // Every navaid, in database order.
    let total = navaids().count();
    log!("navigation: {total} navaids in all\n");

    // Or one at a time.
    if let Ok(first) = get_first_navaid()
        && let Ok(second) = get_next_navaid(first)
    {
        log!("navigation: the second navaid is {}\n", second.get_info().id);
    }
}
```

These are ordinary Rust iterators, so `count`, `filter`, `find` and the rest work. The database has tens of thousands of entries. Going through it all takes a while, so do it once, not every [frame](./Glossary.md#frame).

## Flight Plans

An aircraft can have two navigation devices, the pilot's and the copilot's, each a GPS or an FMS, and each device two flight plans. `FlightPlan` names them:

| `FlightPlan` | Is |
| --- | --- |
| `PilotPrimary`, `CopilotPrimary` | The enroute plan of a GPS, or the active plan of an FMS. |
| `PilotApproach`, `CopilotApproach` | A GPS's approach plan. |
| `PilotTemporary`, `CopilotTemporary` | An FMS's temporary plan. |

Asking for a plan the aircraft's device doesn't have does nothing. All of these need X-Plane 12.1.0 (XPLM 4.1).

```rust,ignore
fn log_flight_plan() {
    let plan = FlightPlan::PilotPrimary;
    let count = count_fms_flight_plan_entries(plan);
```

- `count_fms_flight_plan_entries(plan)` gives the number of entries, and `get_fms_flight_plan_entry_info(plan, index)` each one as an `FmsEntry`. An entry has `id`, `nav_type`, `altitude_ft` (in feet), `latitude`, `longitude` and `nav_ref`. `nav_ref` is `None` for a lat/lon point, and for up to a second after the plan changes, while X-Plane looks the navaid up.
- `get_destination_fms_flight_plan_entry(plan)` is the entry the aircraft is flying to, and `get_displayed_fms_flight_plan_entry(plan)` the one the pilot is looking at. Each has a `set_` form.

Changing a plan:

```rust,ignore
fn edit_flight_plan() {
    let plan = FlightPlan::PilotPrimary;
    // Make entry 0 a point of our own, at 5000 ft, then fly straight to it.
    if let Err(err) =
        set_fms_flight_plan_entry_latlon_with_id(plan, 0, 47.5, -122.3, 5000, "MYPT")
    {
        log!("navigation: {err}\n");
    }
    set_direct_to_fms_flight_plan_entry(plan, 0);
}
```

- `set_fms_flight_plan_entry_info(plan, index, navaid, altitude_ft)` makes an entry a navaid, which must be an airport, fix, VOR or NDB.
- `set_fms_flight_plan_entry_latlon(plan, index, latitude, longitude, altitude_ft)` makes it a point, and `…_with_id` gives the point a name.
- `clear_fms_flight_plan_entry(plan, index)` removes one, and `set_direct_to_fms_flight_plan_entry(plan, index)` flies straight to it.

A whole plan can be saved and loaded as text, in X-Plane's [`.fms` file format](https://developer.x-plane.com/article/flightplan-files-v11-fms-file-format/) (version 11). `Side` picks the pilot's or copilot's device:

```rust,ignore
fn save_and_load() {
    // X-Plane saves an empty plan as text it then refuses to load, so skip one.
    if count_fms_flight_plan_entries(FlightPlan::PilotPrimary) == 0 {
        return;
    }
    // The pilot's flight plan as text, in X-Plane's `.fms` format...
    let text = get_fms_flight_plan(Side::Pilot);
    log!("navigation: the pilot's flight plan:\n{text}\n");
    // ...and loaded into the copilot's side.
    if let Err(err) = load_fms_flight_plan(Side::Copilot, &text) {
        log!("navigation: couldn't load it: {err}\n");
    }
}
```

- **Loading is asynchronous.** X-Plane looks the waypoints up over the next frames (the SDK header says up to about a second), so an entry's `nav_ref` can be `None` just after loading. Read the plan again a little later, from a flight loop.
- **An empty plan can't be loaded back.** X-Plane saves it as text it then refuses ("no point of departure"), which is why the fragment skips an empty plan. `load_fms_flight_plan` fails only for text it can't pass to X-Plane (a NUL byte). X-Plane's own refusal isn't reported.

**The functions without `flight_plan` in their name are the older interface.** These functions (`count_fms_waypoints`, `get_fms_entry_info`, `set_fms_entry_info`, …) are the SDK's interface to a single FMS. They work on any X-Plane 12, but on X-Plane 12.1.0 and later use the flight plan calls above.

## The GPS Destination

```rust,ignore
fn gps_destination() {
    match get_gps_destination() {
        Some(destination) => log!("navigation: GPS to {}\n", destination.get_info().id),
        None => log!("navigation: no GPS destination\n"),
    }
}
```

`get_gps_destination()` gives the navaid the GPS is going to, if any, and `get_gps_destination_type()` its type.

## What Hasn't Been Tried

`ex10_navigation` has been run in X-Plane 12.4.4 on macOS. The library's test bench checks the searches, frequencies and every flight plan call there, with an aircraft that has a GPS or FMS. This chapter's sample and fragments have been compiled, not run.
