# Weather

X-Plane 12 simulates the weather around the aircraft, including wind, cloud, rain, temperature and pressure at every height. A plugin can read it, read the METARs X-Plane downloaded, and add weather reports of its own, which X-Plane mixes into its simulation.

Reading works on any X-Plane 12. Setting and erasing weather (`update_weather`) needs X-Plane 12.3.0 (XPLM 4.2, the `xplm420` [feature](./Glossary.md#cargo-feature), on by default). **It's experimental in the SDK,** and Laminar may change how it works. Some `WeatherInfo` fields need X-Plane 12.3.0 or 12.4.4 (see below). The library's matching example is [`ex16_weather`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex16_weather.rs).

## The Code

```rust,no_run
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

/// The aircraft's latitude and longitude (degrees) and elevation (meters above sea level).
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
```

**Plugins → Weather** has four items. Each writes to [`Log.txt`](./Glossary.md#logtxt):

- **Log weather here** logs the temperature, dewpoint, visibility and wind at the aircraft, and each wind layer.
- **Log nearest METAR** logs the last METAR X-Plane downloaded for the nearest airport. There's none unless real weather is on.
- **Storm here** adds a report at the aircraft, with 2 km visibility, heavy rain, and a gusty wind from the southwest. Look outside, or log the weather again.
- **Erase storm** removes it.

## Call from a Flight Loop, before the Flight Model

The [SDK](./Glossary.md#sdk) says every weather call, reading included, should be made from a [flight loop](./Glossary.md#flight-loop) in the before-flight-model phase, and not every [frame](./Glossary.md#frame). The library can't check this.

So the menu [handler](./Glossary.md#handler) doesn't touch the weather. It notes what to do in `pending` and schedules the flight loop for the next frame:

```rust,ignore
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
```

The flight loop does it, then returns `0.0`, which stops it until the menu schedules it again. The `Action` enum and the `MENU` table tie each menu item to what it asks for, so adding an item is one line.

## Reading the Weather

```rust,ignore
Action::LogWeatherHere => {
    log_weather(&weather_at_location(latitude, longitude, elevation));
}
```

`weather_at_location(latitude, longitude, altitude_m)` gives a `WeatherAtLocation`. It holds the weather X-Plane is simulating at that point (`info`, a `WeatherInfo`), and `detailed`, whether it found an airport's METAR nearby. It works only in the region around the aircraft. Farther away, the numbers mean nothing.

**It's the simulation's output, not what was put in.** X-Plane mixes every report (yours, METARs, its own) into its simulation. Don't expect to read back exactly what you set, even at the same place.

`WeatherInfo`'s fields carry their unit in their name, such as `_c` for degrees Celsius, `_pa` for pascals, `_m` for meters, `_ft` for feet, `_nm` for nautical miles, `_m_per_s` for meters per second, `_true` for degrees true and `_s` for seconds. Ratios go from 0 to 1. The main fields are these:

| Field | Is |
| --- | --- |
| `temperature_c`, `dewpoint_c`, `pressure_pa` | At the altitude asked for. `None` when X-Plane has none. |
| `wind_speed_m_per_s`, `wind_direction_true`, `turbulence` | The wind at the altitude (read only). |
| `visibility_m`, `precipitation_ratio` | At the surface. |
| `pressure_sea_level_pa` | Sea-level pressure. |
| `wind_layers` | 13 wind layers (`WindLayer`). `None` for one that isn't defined. |
| `cloud_layers` | Three cloud layers (`CloudLayer`). A coverage of 0 means no cloud. |
| `temperature_layers_c`, `dewpoint_layers_c`, `troposphere_*`, `age_s`, `radius_nm`, `max_altitude_msl_ft` | X-Plane 12.3.0 (XPLM 4.2) and later. On an older X-Plane, the layers read as `None`. |
| `snow_coverage` | X-Plane 12.4.4 (XPLM 4.4) and later. |

`for layer in info.wind_layers.iter().flatten()` in the sample goes through the defined wind layers only, because `flatten` skips the `None`s.

```rust,ignore
fn clouds_and_layers(weather: &WeatherAtLocation) {
    for cloud in &weather.info.cloud_layers {
        if cloud.coverage > 0.0 {
            log!(
                "weather: cloud type {} from {} m to {} m, {:.0}% cover\n",
                cloud.cloud_type,
                cloud.base_msl_m,
                cloud.top_msl_m,
                cloud.coverage * 100.0
            );
        }
    }
    // Temperatures at X-Plane's fixed heights (X-Plane 12.3.0 and later).
    let known = weather.info.temperature_layers_c.iter().flatten().count();
    log!("weather: {known} temperature layers\n");
}
```

**The SDK doesn't explain two fields** ([SDK discrepancy 14](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#14-xplmweatherinfo_t-fields)). A cloud layer's `cloud_type` is X-Plane's number for the type, and the header doesn't list the values. `snow_coverage` is described as "percent (0-1)", and the library treats it as a ratio from 0 to 1. Neither has been checked.

## METARs

```rust,ignore
match metar_for_airport(&airport) {
    Ok(Some(metar)) => log!("weather: {metar}\n"),
    Ok(None) => log!("weather: no METAR for {airport} (is real weather on?)\n"),
    Err(err) => log!("weather: {err}\n"),
}
```

`metar_for_airport(id)` gives the last METAR X-Plane downloaded for an airport, or `None` if it has none, which is always the case unless real weather is on. **A METAR isn't the weather there now.** It may be old, and X-Plane's simulation has moved on. Use `weather_at_location` for the weather now.

The sample finds the nearest airport as in [Navigation](./18_Navigation.md#searching), with the same `to_f32` helper.

## Setting Weather

```rust,ignore
update_weather(NOW, |batch| {
    batch.set_at_location(latitude, longitude, elevation, &storm());
});
```

`update_weather(mode, closure)` makes changes in one batch. The [closure](./Glossary.md#closure) gets a `WeatherBatch`, and calls its methods. The batch ends when the closure returns, even if it [panics](./Glossary.md#panic), as the SDK requires.

| `WeatherBatch` method | Does |
| --- | --- |
| `set_at_location(latitude, longitude, ground_altitude_msl_m, &info)` | Adds a report at a point, one sample for X-Plane's simulation, not an override. The ground altitude calibrates the pressure. |
| `erase_at_location(latitude, longitude)` | Removes your report there. **Use exactly the coordinates you set it with,** which is why the sample keeps them in `storm_at`. |
| `set_at_airport(id, &info)` | Sets an airport's weather, replacing other sources (downloaded METARs) for it. |
| `erase_at_airport(id)` | Removes yours, so the other sources are used again. |

Erasing removes your report. It doesn't make the weather there clear.

**Build a report from `WeatherInfo::default()`,** which gives nothing, and set what you want. Fields left as `None` (or undefined layers) aren't given, and X-Plane works them out from the rest. Fields marked read only above are ignored. A report reaches `radius_nm` nautical miles out and `max_altitude_msl_ft` feet up. The defaults are the SDK's.

```rust,ignore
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
```

`first_mut()` gives the first wind layer, if there is one, without indexing (which could panic).

### How a Batch Is Applied

`WeatherUpdateMode` says what happens when the batch ends:

| Field | `true` | `false` |
| --- | --- | --- |
| `incremental` | Adds to, or changes, the reports you set before. | Erases all your earlier reports first. |
| `immediately` | Recalculates the weather now. | Uses the new reports from X-Plane's next recalculation, in a minute or two, so the weather doesn't jump. |

`WeatherUpdateMode::default()` is both `false`. It replaces everything you set before, from the next recalculation. The sample's `NOW` is both `true`, so you see the storm at once.

Fog at an airport, then given back:

```rust,ignore
/// Fog: little visibility, and the dewpoint at the temperature (saturated air).
const FOG_VISIBILITY_M: f32 = 300.0;
const FOG_TEMPERATURE_C: f32 = 10.0;

fn fog_at(airport: &str) {
    let fog = WeatherInfo {
        temperature_c: Some(FOG_TEMPERATURE_C),
        dewpoint_c: Some(FOG_TEMPERATURE_C),
        visibility_m: FOG_VISIBILITY_M,
        ..WeatherInfo::default()
    };
    // Replace every report this plugin set before, from X-Plane's next recalculation.
    update_weather(WeatherUpdateMode::default(), |batch| {
        if let Err(err) = batch.set_at_airport(airport, &fog) {
            log!("weather: {err}\n");
        }
    });
}
```

```rust,ignore
fn clear_fog_at(airport: &str) {
    let now = WeatherUpdateMode {
        incremental: true,
        immediately: true,
    };
    update_weather(now, |batch| {
        // Other sources (downloaded METARs, X-Plane's own) are used there again.
        if let Err(err) = batch.erase_at_airport(airport) {
            log!("weather: {err}\n");
        }
    });
}
```

## What Hasn't Been Tried

`ex16_weather` has been run in X-Plane 12.4.4 on macOS, setting and erasing weather at a point and at an airport. This chapter's sample and fragments have been compiled, not run. The cloud type values and the snow coverage unit haven't been checked (SDK discrepancy 14).
