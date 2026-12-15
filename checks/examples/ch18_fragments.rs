// Chapter 18, Navigation: the fragments, checked here. Not a whole program in the book.
use uom::si::frequency::megahertz;
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 18 fragments",
    signature = "com.example.ch18-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {}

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

fn gps_destination() {
    match get_gps_destination() {
        Some(destination) => log!("navigation: GPS to {}\n", destination.get_info().id),
        None => log!("navigation: no GPS destination\n"),
    }
}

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

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}

    fn plugin_enable(&mut self) {
        by_ident();
        walk_the_database();
        gps_destination();
        edit_flight_plan();
        save_and_load();
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
