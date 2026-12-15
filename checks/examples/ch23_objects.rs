// Chapter 23, 3D Objects. Like `ex13_instances` in xplm-oxide, much smaller.
use xplm_oxide::prelude::*;

const MENU_NAME: &str = "Cones";

/// What a menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    PlaceAhead,
    Remove,
}

/// The menu, in order: each item's name and action.
const MENU: [(&str, Action); 2] = [
    ("Place cones ahead", Action::PlaceAhead),
    ("Remove cones", Action::Remove),
];

/// One of X-Plane's own objects, in every X-Plane 12: a ramp cone. The path is relative to the
/// X-Plane folder.
const CONE: &str = "Resources/default scenery/900 roads/ramp_pylon.obj";

/// A row of cones straight ahead of the aircraft: the first 10 m ahead, then every 4 m.
const CONES: u32 = 5;
const FIRST_AHEAD_M: f64 = 10.0;
const SPACING_M: f64 = 4.0;

/// The aircraft's position (local coordinates, meters) and true heading.
struct Aircraft {
    x: DataRefDouble,
    y: DataRefDouble,
    z: DataRefDouble,
    heading: DataRefFloat,
}

impl Aircraft {
    fn find() -> Result<Self, DataRefFindError> {
        Ok(Self {
            x: DataRefDouble::find("sim/flightmodel/position/local_x")?,
            y: DataRefDouble::find("sim/flightmodel/position/local_y")?,
            z: DataRefDouble::find("sim/flightmodel/position/local_z")?,
            heading: DataRefFloat::find("sim/flightmodel/position/psi")?,
        })
    }
}

#[xplm_plugin(
    name = "Objects Plugin in Rust",
    signature = "com.example.objects",
    description = "Places a row of X-Plane's ramp cones on the ground ahead of the aircraft.",
    new = ObjectsPlugin::new,
)]
pub struct ObjectsPlugin {
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// Each menu item's index and action.
    items: Vec<(MenuItemIndex, Action)>,
    aircraft: Option<Aircraft>,
    /// The cone, loaded once.
    cone: Option<ObjectRef>,
    /// Finds the ground's height.
    probe: Option<ProbeRef>,
    /// The placed cones. Dropping an instance removes it.
    cones: Vec<Instance>,
}

impl ObjectsPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            items: Vec::new(),
            aircraft: None,
            cone: None,
            probe: None,
            cones: Vec::new(),
        }
    }

    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        let action = self
            .items
            .iter()
            .find(|(index, _)| Some(*index) == item)
            .map(|&(_, action)| action);
        match action {
            Some(Action::PlaceAhead) => self.place_ahead(),
            Some(Action::Remove) => self.cones.clear(),
            None => {}
        }
    }

    /// Replace any cones with a new row ahead of the aircraft.
    fn place_ahead(&mut self) {
        self.cones.clear();
        let (Some(aircraft), Some(cone)) = (&self.aircraft, &self.cone) else {
            log!("objects: nothing to place\n");
            return;
        };
        let heading = f64::from(aircraft.heading.get());
        // +X is east and +Z south, so "ahead" is (sin, -cos) of the heading.
        let (east, north) = (heading.to_radians().sin(), heading.to_radians().cos());
        let mut ahead = FIRST_AHEAD_M;
        for _ in 0..CONES {
            let x = aircraft.x.get() + east * ahead;
            let z = aircraft.z.get() - north * ahead;
            let y = self.ground_height(x, aircraft.y.get(), z);
            match place(cone, x, y, z, heading) {
                Ok(instance) => self.cones.push(instance),
                Err(err) => log!("objects: couldn't place a cone: {err}\n"),
            }
            ahead += SPACING_M;
        }
        log!(
            "objects: {} cones ahead, on {:.0}° true ({:.0}° magnetic)\n",
            self.cones.len(),
            heading,
            degrees_true_to_magnetic(aircraft.heading.get())
        );
    }

    /// The ground's height under a point: straight down (or up) from `y`, or `y` itself if
    /// the probe finds nothing.
    fn ground_height(&self, x: f64, y: f64, z: f64) -> f64 {
        let Some(probe) = &self.probe else {
            return y;
        };
        match probe_terrain(probe, to_f32(x), to_f32(y), to_f32(z)) {
            Ok(hit) => f64::from(hit.loc_y),
            Err(err) => {
                log!("objects: no ground found: {err}\n");
                y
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

/// One cone at a point, turned to `heading`, staying put when X-Plane moves the local origin.
fn place(cone: &ObjectRef, x: f64, y: f64, z: f64, heading: f64) -> Result<Instance, String> {
    // No datarefs: the cone isn't animated.
    let instance = Instance::create(cone, &[]).map_err(|err| err.to_string())?;
    let at = ObjectDrawInfoDouble::new(x, y, z, 0.0, heading, 0.0);
    // No dataref values either. An instance isn't drawn until its position is set.
    instance
        .set_position_double(&at, &[])
        .map_err(|err| err.to_string())?;
    // X-Plane moves it when the local origin moves, so it needn't be placed again.
    instance.set_auto_shift();
    Ok(instance)
}

/// Narrow a local coordinate to the `f32` the probe takes (see chapter 17).
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the terrain probe"
)]
fn to_f32(meters: f64) -> f32 {
    meters as f32
}

impl Plugin for ObjectsPlugin {
    fn plugin_start(&mut self) {
        match load_object(CONE) {
            Ok(cone) => self.cone = Some(cone),
            Err(err) => log!("objects: couldn't load {CONE}: {err}\n"),
        }
        match create_probe(ProbeType::ProbeY) {
            Ok(probe) => self.probe = Some(probe),
            Err(err) => log!("objects: no terrain probe: {err}\n"),
        }
        match Aircraft::find() {
            Ok(aircraft) => self.aircraft = Some(aircraft),
            Err(err) => log!("objects: couldn't find the aircraft datarefs: {err}\n"),
        }
        if let Err(err) = self.create_menu() {
            log!("objects: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        // The instances, then the object they show.
        self.cones.clear();
        self.cone = None;
        self.probe = None;
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
