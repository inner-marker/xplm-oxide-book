# 3D Objects

A plugin can put 3D [objects](./Glossary.md#object) in X-Plane's world, such as a cone on the ramp, a sign by the runway, or a giant that jumps. The object is an X-Plane OBJ file. The plugin loads it, then shows it in as many places as it likes with [instances](./Glossary.md#instance).

Loading objects, instances, terrain probes and magnetic variation work on any X-Plane 12. Two parts need a newer X-Plane:

- `set_position_double` and `set_auto_shift`, which the sample uses, need X-Plane 12.3.0 (XPLM 4.2, the `xplm420` [feature](./Glossary.md#cargo-feature), on by default).
- `Instance::builder` (several objects in one instance) and coordinate spaces need X-Plane 12.4.4 (XPLM 4.4, the `xplm440` feature, on by default).

The library's matching example is [`ex13_instances`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex13_instances.rs), which places animated, glowing giants near the aircraft.

## The Code

This plugin uses an object every X-Plane 12 has, a ramp cone, so it needs no files of its own:

```rust,no_run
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
```

**Plugins → Cones** has two items:

- **Place cones ahead** puts five cones in a row on the ground in front of the aircraft, and logs the heading, true and magnetic. Choosing it again moves them.
- **Remove cones** takes them away.

## Where Things Are

Objects are placed in [local coordinates](./Glossary.md#local-coordinates), in meters from an origin near the aircraft, with +x east, +y up and +z south. The aircraft's own position is in the `sim/flightmodel/position/local_x`, `local_y` and `local_z` datarefs. "Ahead" on a true heading is `(sin, −cos)` of it in x and z, which is how the sample lays out its row.

**X-Plane moves the local origin from time to time as you fly,** so a place in local coordinates goes stale. To keep a place, keep its latitude, longitude and elevation, and convert when you need it:

```rust,ignore
/// Where a latitude, longitude and elevation is in local coordinates now, and back.
fn round_trip(latitude: f64, longitude: f64, elevation_m: f64) {
    let (x, y, z) = world_to_local_coordinates(latitude, longitude, elevation_m);
    let (back_lat, back_lon, back_elev) = local_to_world_coordinates(x, y, z);
    log!("objects: ({x:.1}, {y:.1}, {z:.1}) is {back_lat:.5}, {back_lon:.5}, {back_elev:.1} m\n");
}
```

| Function | Converts |
| --- | --- |
| `world_to_local_coordinates(latitude, longitude, elevation_m)` | Degrees and meters above sea level to local `(x, y, z)`. |
| `local_to_world_coordinates(x, y, z)` | Back again. |

Or let X-Plane do it. An instance with auto-shift is moved with the origin (below).

## Loading an Object

`load_object(path)` loads an OBJ file and returns an `ObjectRef`. Dropping the `ObjectRef` unloads it. If X-Plane has the object loaded already, the two share it. It fails with `LoadObjectError::LoadFailed` if the file isn't found or isn't a valid OBJ.

**The path is relative to the X-Plane folder,** because X-Plane opens the file itself. The sample's is `Resources/default scenery/900 roads/ramp_pylon.obj`, with `/` between folders, as in the library's examples. Whether X-Plane on Windows accepts `/` here hasn't been checked.

### The Plugin's Own Objects

A plugin's own objects go in its `assets/` folder (see [the appendix](./Appendix_Building_and_Shipping.md#assets)). `plugin_folder()` gives the full path, and `FilePathUtilities::xplane_relative_path` turns it into one relative to the X-Plane folder, or `None` if the plugin isn't inside it:

```rust,ignore
/// The plugin's own object: `<plugin folder>/assets/sign.obj`.
fn load_sign() -> Result<ObjectRef, String> {
    let path = plugin_folder()
        .ok_or("X-Plane has no path for this plugin")?
        .join("assets")
        .join("sign.obj");
    // X-Plane opens the file itself, so it wants the path relative to its own folder.
    let relative = FilePathUtilities::new()
        .xplane_relative_path(&path)
        .ok_or("the plugin isn't inside the X-Plane folder")?;
    load_object(&relative).map_err(|err| format!("{relative}: {err}"))
}
```

### From X-Plane's Library

X-Plane's scenery library gives objects virtual paths, such as `lib/airport/Ramp_Equipment/Chocks_1.obj`, which scenery packages can replace, sometimes only in some areas. `lookup_objects(virtual_path, latitude, longitude)` gives every file the library has for one, at a place, ready for `load_object`. An unknown path gives an empty list.

```rust,ignore
/// A wheel chock from X-Plane's library, as it would be at this latitude and longitude.
fn library_chock(latitude: f32, longitude: f32) -> Option<ObjectRef> {
    let paths = match lookup_objects("lib/airport/Ramp_Equipment/Chocks_1.obj", latitude, longitude)
    {
        Ok(paths) => paths,
        Err(err) => {
            log!("objects: {err}\n");
            return None;
        }
    };
    // Every file the library has for it; any one will do.
    let path = paths.first()?;
    load_object(path).ok()
}
```

### Without Stopping the Sim

`load_object` blocks until the object is loaded. For a large one, `load_object_async(path, closure)` returns at once, and X-Plane runs the [closure](./Glossary.md#closure) on the [main thread](./Glossary.md#main-thread) when the load is done, with the `ObjectRef` or an error. The closure isn't a method of the [plugin struct](./Glossary.md#plugin-struct), so it reaches it with [`with_state`](./Glossary.md#with_state):

```rust,ignore
/// Load the sign without stopping the sim, and keep it when it arrives.
fn load_sign_later(path: &str) {
    let started = load_object_async(path, |loaded| match loaded {
        Ok(sign) => {
            if let Err(err) = MyPlugin::with_state(|plugin| plugin.sign = Some(sign)) {
                log!("objects: couldn't keep the sign: {err:?}\n");
            }
        }
        Err(err) => log!("objects: {err}\n"),
    });
    if let Err(err) = started {
        log!("objects: {err}\n");
    }
}
```

A load can't be cancelled. If the object isn't wanted when it arrives, drop it. If the plugin is unloaded first, the closure never runs.

## Instances

```rust,ignore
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
```

An instance shows a loaded object at one place. `Instance::create(object, datarefs)` makes one, and dropping the `Instance` removes it. An instance keeps its own hold on the object, so the `ObjectRef` could be dropped once the instances exist. The sample keeps it, to place more cones later.

**Create and drop instances outside an after-flight-model flight loop.** Use a before-flight-model flight loop, a command or menu handler, or `plugin_start` or `plugin_enable`. The sample creates its cones from a menu handler. From an after-flight-model loop, X-Plane 12.4.4 logs "created an instance … during a post-flightloop callback. This is discouraged".

**An instance isn't drawn until its position is set.** It has these methods:

| Method | Does |
| --- | --- |
| `set_position(at, values)` | Places it, with an `ObjectDrawInfo`. That's `x`, `y`, `z` in local coordinates, and `pitch`, `heading` and `roll` in degrees, as `f32`s. |
| `set_position_double(at, values)` | The same with an `ObjectDrawInfoDouble`, in `f64`s, for precision far from the origin. Needs X-Plane 12.3.0 (XPLM 4.2). |
| `set_auto_shift()` | X-Plane moves the instance when the local origin moves, so a still object is placed only once. Needs X-Plane 12.3.0 (XPLM 4.2). |

Set positions from a [flight loop](./Glossary.md#flight-loop) in either phase, or a user interface [callback](./Glossary.md#callback), such as the sample's menu [handler](./Glossary.md#handler).

<div class="warning">

Setting an instance's position from a drawing callback gives an undefined result, the [SDK](./Glossary.md#sdk) says. Set it from a flight loop or a user interface callback instead.

</div>

An instanced object can't have manipulators (parts the user clicks), `ATTR_hard` (a surface aircraft can stand on), or anything else that needs it to be part of the scenery or an aircraft.

### Animating with Datarefs

An OBJ can animate with [datarefs](./Glossary.md#dataref). It can turn a part by a dataref's value, or show or hide it. **Each instance has its own copy of the datarefs it's created with,** and `set_position`'s `values` are those copies, one `f32` per dataref, in the same order. So many instances of one object can each move their own way. The sample's cone isn't animated, so it lists none and passes `&[]`.

Laminar's two rules for this ([XPLMInstance: Two Tricks](https://developer.x-plane.com/2020/04/xplminstance-two-tricks/)):

1. **Register custom datarefs before loading the object.** Otherwise X-Plane turns off the animations that use them.
2. **List them on the instance.** X-Plane reads the instance's copies, not the dataref, whose value is never asked for.

```rust,ignore
/// The sign's custom dataref, which turns it: registered before the sign is loaded, or
/// X-Plane turns off the animation that uses it.
const SPIN: &str = "example/sign/spin";

fn load_animated_sign(&mut self) {
    match DataRefFloat::create(SPIN, 0.0) {
        Ok(spin) => self.spin = Some(spin),
        Err(err) => log!("objects: {err}\n"),
    }
    match load_sign() {
        Ok(sign) => self.sign = Some(sign),
        Err(err) => log!("objects: {err}\n"),
    }
}
```

```rust,ignore
/// Two signs, each turned its own way: the instance has its own copy of the dataref.
fn two_signs(&mut self, x: f32, y: f32, z: f32) -> Result<(), InstanceError> {
    let Some(sign) = &self.sign else {
        return Ok(());
    };
    for (offset, spin) in [(0.0, 0.0), (5.0, 90.0)] {
        let instance = Instance::create(sign, &[SPIN])?;
        // One value for each dataref listed, in the same order.
        instance.set_position(&ObjectDrawInfo::new(x + offset, y, z, 0.0, 0.0, 0.0), &[spin])?;
        self.instances.push(instance);
    }
    Ok(())
}
```

`set_position` returns `InstanceError::WrongValueCount` if there isn't exactly one value per dataref. Sim datarefs an object uses but the instance doesn't list are read from the sim as usual, the same for every instance.

### Several Objects, and Other Spaces

`Instance::builder()` (X-Plane 12.4.4, XPLM 4.4) makes one instance of several objects, each at a fixed offset, that move together. It can also choose the `CoordinateSpace` its positions are in:

| `CoordinateSpace` | Positions are |
| --- | --- |
| `World` | In local coordinates (the default, and the only one before X-Plane 12.4.4). |
| `AircraftInterior { aircraft }`, `AircraftExterior { aircraft }` | Relative to an aircraft's center of gravity, with +x the right wing, +y up and +z the tail. 0 is the user's aircraft. Interior is for the cockpit and cabin, exterior for the outside. X-Plane treats them alike for now. |
| `Camera` | Relative to the camera. |

```rust,ignore
/// Two cones on the aircraft, by its wingtips: positions are relative to the aircraft (+X
/// right wing, +Y up, +Z tail), so they go where it goes. Needs X-Plane 12.4.4.
fn wingtip_cones(cone: &ObjectRef) -> Result<Instance, InstanceError> {
    const HALF_SPAN_M: f32 = 5.5;
    let instance = Instance::builder()
        .object(cone, ObjectDrawInfo::new(-HALF_SPAN_M, 0.0, 0.0, 0.0, 0.0, 0.0))
        .object(cone, ObjectDrawInfo::new(HALF_SPAN_M, 0.0, 0.0, 0.0, 0.0, 0.0))
        .coordinate_space(CoordinateSpace::AircraftExterior { aircraft: 0 })
        .build()?;
    // At the aircraft's center of gravity, unturned: the cones keep their offsets from it.
    instance.set_position(&ObjectDrawInfo::default(), &[])?;
    Ok(instance)
}
```

`set_coordinate_space` changes an instance's space later, without it jumping. The builder's `auto_shift(true)` is `set_auto_shift`.

## The Ground

```rust,ignore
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
```

The aircraft's height isn't the ground's. To stand an object on the ground, ask a **terrain probe**. `create_probe(ProbeType::ProbeY)` makes one (the only type there is). Make one and reuse it. `probe_terrain(probe, x, y, z)` looks straight down (or up) from a point, in local coordinates, and gives a `ProbeInfo`:

- `loc_x`, `loc_y`, `loc_z` say where it hit, in local coordinates. `loc_y` is the ground's height.
- `norm_vec_x`, `_y`, `_z` give the slope there, as the surface's normal.
- `velocity_x`, `_y`, `_z` say how fast the surface moves (a carrier deck).
- `is_wet` says whether it's water.

It fails with `ProbeError::Missed` if there's no terrain under the point. Probing is relatively slow, so don't probe many points every [frame](./Glossary.md#frame).

## Magnetic Headings

```rust,ignore
/// The magnetic variation somewhere: how far magnetic north is from true north, in degrees.
fn variation_at_ksea() {
    let variation = get_magnetic_variation(47.449, -122.309);
    log!("objects: the variation at KSEA is {variation:.1}°\n");
}
```

| Function | Gives |
| --- | --- |
| `get_magnetic_variation(latitude, longitude)` | How far magnetic north is from true north, at a place, in degrees. |
| `degrees_true_to_magnetic(heading)` | A true heading as magnetic, **at the user's aircraft**. |
| `degrees_magnetic_to_true(heading)` | And back, at the user's aircraft. |

The sample logs its heading both ways. `psi` is true.

## What Isn't Wrapped

`XPLMDrawObjects` is deprecated in favor of instances, so it isn't wrapped. X-Plane's legacy drawing calls (`draw_string`, `draw_number`, `draw_translucent_box`), in the same module as the coordinate conversions, are wrapped but not covered by this book. They draw only in OpenGL drawing. In Panel Graphics windows and avionics devices they draw nothing, and X-Plane logs an error, so use `Font::draw_string` there ([Panel Graphics](./11_Panel_Graphics.md#text)). The library's docs say a widget's `Draw` message is the place to use them, but that hasn't been checked in X-Plane.

## What Hasn't Been Tried

`ex13_instances` and the library's test bench have been run in X-Plane 12 on macOS. They tried loading the stock cone and a library chock, `load_object_async`, instances with their own dataref values, `set_position_double` and `set_auto_shift` (called, without errors), several objects in one instance, aircraft space, and probing for the ground. Whether auto-shift keeps an instance in place across a real shift of the origin hasn't been watched. This chapter's sample and fragments have been compiled, not run.
