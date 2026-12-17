# 11: xplm-oxide 0.2.0 (library plan 36)

**Status:** done 2026-12-17, on `dev`; merges to `main` with plan 10 (decision 1).

xplm-oxide and xplm-oxide-macro 0.2.0 are released (2026-12-17); xplm-oxide-sys and cargo-xplm stay at 0.1.0. The release has the compressed sounds (plan 10, already written on `dev`) and the flight keys X-Plane reads but Laminar's page doesn't list (library plan 36, `../xplm-oxide/docs/sub-plans/archive/36-undocumented-flight-keys.md`, "Notes for the book"). Readers should depend on `xplm-oxide = "0.2"`.

Every name below was checked against `src/wrappers/xplmwrap_planes/flight.rs` and `livery.rs`. The book's current samples already compile against 0.2.0 (`cargo clippy --examples --all-features -- -D warnings`, 2026-12-17).

## Changes

### Versions

- `xplm-oxide = "0.1"` becomes `"0.2"` in Barebones, Dear ImGui, the Appendix, and Sound (plan 10's `features = ["ogg"]` line).
- Not changed: the Introduction's "from 0.1 to 0.2" (an example of how versions work, still true), and Barebones' `version = "0.1.0"` (the reader's own plugin).

### 19: Aircraft and Flights

- **The field table:** `aircraft` mentions `with_livery_index`; `weather` mentions `RealAt`; `weight` mentions a payload total and slung loads; a new row for `start_with_running_engines`.
- **Liveries** (new subsection under "Starting a New Flight"): `Livery::Name` or `Livery::Index`, built with `with_livery(name)` or `with_livery_index(n)`. `liveries(aircraft_path)` lists the livery folders in X-Plane's order (alphabetical, as seen in X-Plane 12.4.4): index 0 is the default livery, list entry 0 is index 1, and an empty folder still counts. The index is checked against the folders on disk when the flight is sent, because X-Plane would silently fall back to the default livery (`FlightError::LiveryIndex`, or `FlightError::Liveries` if the folder can't be read). A compiled fragment.
- **Weight and slung loads** (new subsection): `payload_total_kg` (X-Plane spreads it over the stations; the station list may be empty) and `payload_cg_offset_m` (needs a total; it only shifts payload between stations, so the CG moves much less than asked, and a forward offset may do nothing). `slung_load` (an object) or `slung_weight_kg` (X-Plane's checkered cube), not both. A warning box: the aircraft must have a slung load set up in Plane Maker or nothing hangs; X-Plane caps the weight at the aircraft's maximum without an error; a slung load persists, so a new flight doesn't clear it.
- **Real weather's clock:** `FlightWeather::RealAt(RealWeatherClock::SimClock | RealWorld)`, one sentence by "A Fuller Flight".
- **`start_with_running_engines`:** a new flight only (ignored in an update). It behaved the same as `engines_running` in every case tried, so the sample keeps `engines_running`.
- **Errors:** `Flight(FlightError)` also covers a field that needs another, two fields that conflict, and a livery number past the end. `FlightError` is `#[non_exhaustive]`, so a `match` needs a `_` arm.
- **`#[non_exhaustive]` paragraph:** add `AircraftSpec` (build it with `AircraftSpec::new`).
- **Raw JSON paragraph:** the typed `Flight` now also covers the keys X-Plane reads that the page doesn't list, with SDK discrepancy 21 linked.
- **What Hasn't Been Tried:** livery order for names with capitals or digits; taking a slung load off.

### Checks crate

- `checks/examples/ch19_fragments.rs` gains the new fragments, kept identical to the book's copies.

### Plan 10

- Its `Cargo.toml` line says `"0.2"`. Its status becomes done, and it moves to `plans/archive/` with this one.

## Decisions (2026-12-17)

1. **Plans 10 and 11 reach `main` together,** in one merge, so the book switches to 0.2 in one publish.
2. **The new keys are woven into chapter 19** where each belongs (new "Liveries" and "Weight and Slung Loads" subsections, table rows), not collected in one section.
3. **Two new compiled fragments:** `last_livery` (lists the liveries, picks the last by number) and `hang_a_load` (a slung weight in an update).
