# 07: The Simulation chapters (17 to 23)

**Status:** done 2026-12-14 (approved 2026-12-14).

The Simulation group of [plan 02](02-cover-the-rest-of-the-crate.md): chapters 17 Camera, 18 Navigation, 19 Aircraft and Flights, 20 Weather, 21 Sound, 22 Map and 23 3D Objects. Written one at a time, in this order, each reviewed and committed on its own. The first adds the "The Simulation" part heading to `SUMMARY.md`, after Between Plugins and before Additional Topics.

Each chapter follows chapters 7 to 16: a whole plugin first (a copy of `checks/examples/chN_*.rs`), then a section per part of it, then the rest of the API in tables and short fragments (checked in `checks/examples/chN_fragments.rs`). Glossary links at first use; new terms are added to the glossary in the same step.

Plan 02 had Sound at XPLM 4.2. The header has it at 4.0 (`#if defined(XPLM400)`), and the library doesn't gate it, so it works on any X-Plane 12.

## Decisions (2026-12-14)

1. **No asset files of their own.** Sound: a short tone made in code (`PcmSound::new` from samples). Objects: X-Plane's own (such as `chock_large.obj`). Map: a layer with text labels only; icons are a fragment, pointing to `ex18_map_trail`'s icon sheet. Readers build and install with nothing to copy.
   **But chapters 21 and 23 still show loading from files,** as compiled fragments: a WAV (`PcmSound::from_wav`) and an OBJ (`load_object`) read from a notional `assets/` folder next to the plugin's platform folder (`plugin_folder()`, and `xplane_relative_path` for paths X-Plane opens itself). (User's note, 2026-12-14.)
2. **Chapter 19's sample** logs the aircraft and starts a new flight from a typed `Flight` description (at an airport), from menu items. AI aircraft and the other changes are fragments.
3. **Chapter 20's sample** reads, sets and erases weather, like `ex16_weather`: menu items read the weather and the nearest METAR, add a storm at the aircraft and erase it, all done from a before-flight-model flight loop. The chapter says plainly that setting weather is experimental.

## 17: Camera (`17_Camera.md`)

**Sample (`ch17_camera`):** a Plugins menu item takes the camera until the user picks another view, and places it every frame beside the aircraft, looking at it. A second item gives it back. Like `ex9_camera_control`.

**Sections:** what controlling the camera means; `CameraControlHandle::create` / `create_plugin_fn`, `CameraControlDuration` (`UntilViewChanges`, `Forever`); the callback (`CameraPosition`, local coordinates, angles; `is_losing_control`, returning `false` to give up); dropping the handle gives the camera back (`dont_control_camera`); `read_camera_position`, `is_camera_being_controlled`; local coordinates in short, linking chapter 23.

**Needs:** any X-Plane 12.

## 18: Navigation (`18_Navigation.md`)

**Sample (`ch18_navigation`):** on the first flight loop after enabling, logs the airport nearest the aircraft (`find_navaid` with `NavType`), the number of VORs (`navaids_of_type`), and the pilot's flight plan entries. Like `ex10_navigation`.

**Sections:** navaids and `NavRef`; finding (`find_navaid` with a name, ID, position and type; `NavRefCriteria`), iterating (`navaids`, `navaids_of_type`), `get_info` / `NavaidInfo`; **why the sample waits for the first flight loop** (discrepancy 17: a type search during start-up stays empty for the whole session); the GPS destination; the FMS: the legacy entry calls and the X-Plane 12.1 flight plans (`FlightPlan`, `Side`, `get_fms_flight_plan`, `load_fms_flight_plan`, entries, direct-to), as a table and fragments.

**Needs:** any X-Plane 12; the flight plan calls need X-Plane 12.1.0 (`xplm410`).

**Limits:** discrepancy 17.

## 19: Aircraft and Flights (`19_Aircraft_and_Flights.md`)

**Sample (`ch19_aircraft`, decision 2):** menu items log the user's aircraft and the others, and start a new flight in the same aircraft at an airport from a `Flight` description. Like part of `ex15_planes`.

**Sections:** the user's aircraft and the others (`count_aircraft`, `aircraft_model`); moving the user (`place_user_at_airport`, `place_user_at_location`), changing aircraft (`set_users_aircraft`); starting and changing flights from a typed `Flight` (`FlightStart`, `FlightTime`, `FlightWeather`, failures, weight, …; `init_flight`, `update_flight`, `to_json`, the JSON forms) and where they may be called from; the messages X-Plane sends during these calls (delivered after the handler returns, chapter 7); AI aircraft: `PlanesAccess::acquire` / `acquire_or_wait`, `set_aircraft_model`, `set_active_aircraft_count`, `disable_ai`, releasing.

**Needs:** any X-Plane 12; `Flight` and `init_flight` / `update_flight` need X-Plane 12.4.0 (`xplm430`).

**Limits:** discrepancies 15 (the acquire model list is ignored), 18 (froze after disabling AI), 21 (the flight JSON page and X-Plane's parser disagree); the parts of `Flight` that had no visible effect in `ex15` (incursions).

## 20: Weather (`20_Weather.md`)

**Sample (`ch20_weather`, decision 3):** menu items **Log weather here**, **Log nearest METAR**, **Storm here** and **Erase storm**. Each sets a request; a flight loop in the before-flight-model phase does it, as the SDK asks. Like `ex16_weather`.

**Sections:** when to call (the pre-flight-model flight loop, not every frame); reading (`weather_at_location`, `WeatherInfo`, units in field names; it's the simulation's output, not an echo); METARs (`metar_for_airport`, real weather only); setting and erasing (`set_at_location`, `set_at_airport`, `erase_*`, `WeatherBatch`, `update_weather`), experimental.

**Needs:** reading works on any X-Plane 12; the newer `WeatherInfo` fields and setting need X-Plane 12.3.0 (`xplm420`), some fields X-Plane 12.4.4 (`xplm440`).

**Limits:** discrepancy 14 (`XPLMWeatherInfo_t` fields); setting is experimental.

## 21: Sound (`21_Sound.md`)

**Sample (`ch21_sound`):** a menu item plays a short tone made in code (decision 1) at the aircraft, in 3D, with a fade distance. Like `ex17_jumping_giant`'s thud.

**Sections:** `PcmSound` (`new` from samples, `from_wav`); `AudioBus`; `play` / `play_then` and `PlayingSound` (position, fade distance, cone, volume, pitch, `stop`); lifetimes (dropping a `PlayingSound` doesn't stop it; `SoundError::Finished` once it's over, also after X-Plane rebuilds its sound system); main thread only; FMOD access isn't wrapped.

**Needs:** any X-Plane 12.

## 22: Map (`22_Map.md`)

**Sample (`ch22_map`):** a layer on X-Plane's map window that labels the aircraft's position with its altitude, kept across map re-creation with `keep_in`; labels only (decision 1), icons as a fragment. Like `ex18_map_trail`, smaller.

**Sections:** X-Plane's maps (`MapId::UserInterface`, `MapId::Ios`) and layers (`MapLayerSpec`, `MapLayerType`, `create`, `keep_in`); drawing with closures (`on_icons`, `on_labels`, `on_prepare_cache`); the projection (`project`, `unproject`, `north_heading`, `scale_meter`, only valid during the call); icon sheets (`IconSheet`, `draw_icon`, `IconPlacement`); when maps exist (`on_map_created`, `map_exists`; discrepancy 8).

**Needs:** any X-Plane 12.

**Limits:** discrepancy 8; the IOS map's lifetime after it's opened hasn't been checked.

## 23: 3D Objects (`23_3D_Objects.md`)

**Sample (`ch23_objects`):** places an object a little ahead of the aircraft with an instance, kept in place as X-Plane moves its local origin: one of X-Plane's own objects (decision 1). Like `ex13_instances`, much smaller.

**Sections:** coordinates (local OpenGL coordinates, `world_to_local_coordinates`, `local_to_world_coordinates`, why the local origin moves); loading objects (`load_object`, `load_object_async`, `lookup_objects` for library paths, `ObjectRef`, paths relative to X-Plane's folder, `xplane_relative_path`); instances (`Instance::create`, the datarefs an instance sets, `set_position`, `set_position_double`; `Instance::builder` for several objects and `CoordinateSpace` for aircraft space, X-Plane 12.4.4); terrain probes (`ProbeRef`, `probe_terrain`, putting an object on the ground); magnetic variation (`get_magnetic_variation`, `degrees_true_to_magnetic`).

**Needs:** any X-Plane 12; `set_position_double` needs X-Plane 12.3.0 (`xplm420`); multi-object instances and coordinate spaces need X-Plane 12.4.4 (`xplm440`).

**Limits:** datarefs an object animates with must exist before it's loaded (Laminar's first "trick" for instances); the legacy text calls in `xplmwrap_graphics` are left out, as in plan 05.

## To check while writing

- **Ch 17:** that a `create_plugin_fn` camera callback isn't affected by the plugin struct being busy (the camera callback runs during drawing).
- **Ch 18:** that the nearest-airport search in `ex10` matches the API as it is now.
- **Ch 19:** where `init_flight` and `update_flight` may be called from (the module docs say), and what the sample's menu handler must do around it.
- **Ch 21:** how loud the tone is with the bus's default volume, so the sample doesn't startle anyone; making the samples without `as` (a square wave of `i16`s needs none).
- **Ch 22:** the icon fragment can't run without an icon sheet; it's compiled only, and points to `ex18_map_trail_assets`.
- **Ch 23:** the right relative path for X-Plane's own objects on every platform.

## Library problems found while planning

1. `CameraPosition` holds `f32`s, but `world_to_local_coordinates` returns `f64`s, so every plugin that places the camera in the world needs an `as` conversion (as `ex9` does). A constructor from `f64` local coordinates, or from latitude, longitude and elevation, would avoid it.
2. `NavaidInfo::frequency` is a `uom` `Frequency`, but xplm-oxide doesn't re-export `uom`, so reading it in a unit needs the plugin to depend on `uom` at the same version (a mismatch gives confusing type errors).
3. `NavRefCriteria`'s `latitude` and `longitude` (and `set_fms_*_latlon`) take `f32`, while the position datarefs are `f64`: every nearest-navaid search needs an `as` conversion.
4. `load_fms_flight_plan` returns `Ok` when X-Plane refuses the text (an empty plan's saved text, for one); its docs don't say so.
5. `NavaidInfo::height`'s unit and `heading`'s reference (true or magnetic) are still unverified (the docs say so).
6. `flight.rs`'s docs give the Cessna's path as `Aircraft/Laminar Research/Cessna 172SP/Cessna_172SP.acf`; the library's in-sim notes (plan 25) name the folder `Cessna 172 SP`. One of them is wrong.
7. No helper gives the user's aircraft as an `AircraftSpec` (its path relative to the X-Plane folder, with `/` separators): `ex15` and this book each write `this_aircraft` and `slash_separated` themselves.

## Progress

- [x] Plan approved (2026-12-14)
- [x] 17 Camera, and the "The Simulation" part heading (2026-12-14): `ch17_camera` starts from the current view (`read_camera_position`), not beside the aircraft: `CameraPosition` holds `f32`s and `world_to_local_coordinates` gives `f64`s, and narrowing needs `as` (user's decision). The aircraft-relative placement is a fragment with one `#[expect(clippy::as_conversions)]` helper, explained. Glossary: Local coordinates. Not run in-sim
- [x] 18 Navigation (2026-12-14): `ch18_navigation` (searches from its first flight loop; `to_f32` helper with `#[expect]`, as `NavRefCriteria` takes `f32` degrees), `ch18_fragments` (by ident with a `uom` frequency, walking the database, editing, saving and loading flight plans, the GPS destination). `checks/Cargo.toml` now depends on `uom = "0.38"` (xplm-oxide's version) for the frequency units. Flight plan notes (asynchronous loading, empty plans can't be loaded back) come from the test bench. Not run in-sim
- [x] 19 Aircraft and Flights (2026-12-14): `ch19_aircraft` (log, new flight at KSEA 16L, make it night; X-Plane's messages logged after the handler), `ch19_fragments` (moving and changing the aircraft, an air start with time, real weather and a failure, `to_json`, raw JSON, AI aircraft and `ReleasePlanes`). `FlightUpdate` and `Flight` are `#[non_exhaustive]`, so the sample sets fields on the default. Cessna folder name: `Cessna 172 SP`, from the library's in-sim notes (plan 25). Not run in-sim
- [x] 20 Weather (2026-12-14): `ch20_weather` (log the weather and the nearest METAR, add and erase a storm at the aircraft; menu items set `pending`, a before-flight-model flight loop does the work), `ch20_fragments` (fog at an airport and clearing it, cloud and temperature layers). Says setting is experimental, and links SDK discrepancy 14. Not run in-sim
- [x] 21 Sound (2026-12-14): `ch21_sound` (a triangle-wave tone made with integer arithmetic, so no `as`; Beep on the UI bus with `play_then`, a looping 3-D tone at the aircraft with a fade distance, Stop), `ch21_fragments` (a WAV from `plugin_folder()/assets/`, volume, pitch and cone, `make_2d` and `Finished`, dropping finished handles). Links the appendix's Assets section. Not run in-sim
- [x] 22 Map (2026-12-14): `ch22_map` (a markings layer with a checkbox, kept in the map window with `keep_in`, labelling the aircraft with its altitude; the label closure owns its datarefs), `ch22_fragments` (an icon sheet from `plugin_folder()/assets/` through `xplane_relative_path`, an arrow turned with `north_heading`, layers in both maps, `MapLayer::create` when the map exists, `on_map_created`, `on_prepare_cache`, `scale_meter`). Map y up from plan 17's in-sim run; discrepancy 8 linked. Not run in-sim
- [x] 23 3D Objects (2026-12-14): `ch23_objects` (five of X-Plane's ramp cones, `ramp_pylon.obj`, placed from the menu handler on the ground ahead, with a terrain probe, `set_position_double` and `set_auto_shift`; heading logged true and magnetic), `ch23_fragments` (an OBJ from `plugin_folder()/assets/` through `xplane_relative_path`, a library chock with `lookup_objects`, `load_object_async` with `with_state`, a custom dataref registered before loading and two instances with their own values, wingtip cones with `Instance::builder` in aircraft space, world/local round trip, magnetic variation). Glossary: Instance, Object. Chapter 13's "to come" now links here. Not run in-sim
