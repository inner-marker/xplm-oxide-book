# Camera

A plugin can take X-Plane's camera and decide, every [frame](./Glossary.md#frame), where it is and where it looks. Use it for a replay, a tour around the aircraft, or a view of something the plugin draws. While it has the camera, the user's own views don't move it.

The camera works on any X-Plane 12. The library's matching example is [`ex9_camera_control`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex9_camera_control.rs), which places the camera beside the aircraft.

## The Code

```rust,no_run
use xplm_oxide::prelude::*;

/// The sim's clock, in seconds since X-Plane started.
const CLOCK: &str = "sim/time/total_running_time_sec";
const MENU_NAME: &str = "Camera Tour";

/// How fast the camera turns, in degrees a second, and rises, in meters a second.
const TURN_RATE: f32 = 20.0;
const RISE_RATE: f32 = 2.0;
/// How far it rises before it stops, in meters.
const MAX_RISE: f32 = 50.0;

#[xplm_plugin(
    name = "Camera Plugin in Rust",
    signature = "com.example.camera",
    description = "Takes the camera from the current view and turns it slowly.",
    new = CameraPlugin::new,
)]
pub struct CameraPlugin {
    /// Controls the camera while `Some`. Dropping it gives the camera back.
    camera: Option<CameraControlHandle>,
    /// Where the view was when we took the camera, and when.
    start: CameraPosition,
    start_time: f32,
    clock: Option<DataRefFloat>,
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    take_item: Option<MenuItemIndex>,
    release_item: Option<MenuItemIndex>,
}

impl CameraPlugin {
    fn new() -> Self {
        Self {
            camera: None,
            start: CameraPosition::default(),
            start_time: 0.0,
            clock: None,
            menu: None,
            plugins_menu_item: None,
            take_item: None,
            release_item: None,
        }
    }

    /// Take the camera where the view is now. It's ours until the user picks another view.
    fn take_camera(&mut self) {
        let Some(clock) = &self.clock else {
            log!("camera: no clock, so no tour\n");
            return;
        };
        self.start = read_camera_position();
        self.start_time = clock.get();
        // A new handle replaces any old one; the old one's drop then leaves the camera alone.
        self.camera = Some(CameraControlHandle::create_plugin_fn::<Self>(
            CameraControlDuration::UntilViewChanges,
            Self::on_camera,
        ));
        log!("camera: took the camera\n");
    }

    /// The camera callback: X-Plane calls it every frame while we have the camera. Fill in the
    /// whole position and return `true` to keep it, or return `false` to give it back.
    fn on_camera(&mut self, position: &mut CameraPosition, is_losing_control: bool) -> bool {
        if is_losing_control {
            // The user picked another view. The return value is ignored now.
            log!("camera: X-Plane took the camera back\n");
            return false;
        }
        let Some(clock) = &self.clock else {
            return false;
        };
        let seconds = clock.get() - self.start_time;
        *position = CameraPosition {
            y: self.start.y + (seconds * RISE_RATE).min(MAX_RISE),
            heading: (self.start.heading + seconds * TURN_RATE).rem_euclid(360.0),
            // The rest as it was: place, pitch, roll and zoom.
            ..self.start
        };
        true
    }

    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        if item.is_some() && item == self.take_item {
            self.take_camera();
        } else if item.is_some() && item == self.release_item {
            // Dropping the handle gives the camera back, if it still has it.
            self.camera = None;
            log!("camera: gave the camera back\n");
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
        self.take_item = Some(
            menu.append_item("Take the camera")
                .map_err(|err| err.to_string())?,
        );
        self.release_item = Some(
            menu.append_item("Give the camera back")
                .map_err(|err| err.to_string())?,
        );
        self.menu = Some(menu);
        Ok(())
    }
}

impl Plugin for CameraPlugin {
    fn plugin_start(&mut self) {
        match DataRefFloat::find(CLOCK) {
            Ok(clock) => self.clock = Some(clock),
            Err(err) => log!("camera: couldn't find {CLOCK}: {err}\n"),
        }
        if let Err(err) = self.create_menu() {
            log!("camera: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        // Give the camera back while X-Plane is still running.
        self.camera = None;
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

**Plugins → Camera Tour → Take the camera** takes the camera where your view is now. It turns slowly to the right, and rises 2 m a second for 25 seconds. Pick any view (press a view key, or use the View menu) and X-Plane takes the camera back. [`Log.txt`](./Glossary.md#logtxt) then says `camera: X-Plane took the camera back`. **Give the camera back** does the same from the menu.

## Taking the Camera

```rust,ignore
self.camera = Some(CameraControlHandle::create_plugin_fn::<Self>(
    CameraControlDuration::UntilViewChanges,
    Self::on_camera,
));
```

A `CameraControlHandle` controls the camera while it exists. It's a [handle](./Glossary.md#handle), so keep it in the [plugin struct](./Glossary.md#plugin-struct), and **drop it to give the camera back**.

`CameraControlDuration` says how long you want the camera:

| Duration | Until |
| --- | --- |
| `UntilViewChanges` | The user picks another view. X-Plane then takes the camera back. |
| `Forever` | Your [callback](./Glossary.md#callback) returns `false`, you drop the handle, your plugin is disabled, or another plugin takes the camera. |

There are two ways to make one:

- `CameraControlHandle::create_plugin_fn::<Self>(duration, Self::method)` calls a method on the plugin struct, as the sample does. If the plugin struct is busy when X-Plane calls it, the library logs it and keeps the camera where it was for that frame.
- `CameraControlHandle::create(duration, closure)` calls a [closure](./Glossary.md#closure) that keeps its own state:

```rust,ignore
fn with_closure() -> CameraControlHandle {
    // Hold the camera 100 m above the local origin, looking north, until we give it back.
    CameraControlHandle::create(CameraControlDuration::Forever, |position, is_losing_control| {
        if is_losing_control {
            return false;
        }
        *position = CameraPosition {
            y: 100.0,
            ..CameraPosition::default()
        };
        true
    })
}
```

**Only one plugin has the camera at a time.** Taking it again, by you or another plugin, replaces the old controller. X-Plane stops calling the old callback, and dropping the old handle then leaves the camera alone. `handle.is_in_control()` says whether yours still has it.

## The Callback

```rust,ignore
fn on_camera(&mut self, position: &mut CameraPosition, is_losing_control: bool) -> bool {
```

X-Plane calls it once a frame, as it draws, with a `CameraPosition` to fill in:

| Field | Meaning |
| --- | --- |
| `x`, `y`, `z` | Where the camera is, in meters, in [local coordinates](./Glossary.md#local-coordinates) (+x east, +y up, +z south). |
| `pitch` | Degrees, positive up. |
| `heading` | Degrees true, 0 north, increasing clockwise. |
| `roll` | Degrees, positive right wing down. |
| `zoom` | 1.0 is normal. Above zooms in, below zooms out. |

- **Fill in every field,** and return `true` to keep the camera. What's in `position` when the callback starts is undefined, so don't build on it. The sample builds the new position from `self.start` instead (`..self.start` copies the fields it doesn't set).
- **Return `false` to give the camera back.** The callback isn't called again.
- **When X-Plane takes the camera away**, the callback is called once more with `is_losing_control` set to `true`. The position doesn't matter then, and the return value is ignored. Use it to tidy up or log.

The callback runs every frame, so keep it cheap. Here it's a [dataref](./Glossary.md#dataref) read and some arithmetic.

## Starting from the Current View

`read_camera_position()` gives the camera's position now, whoever controls it. The sample reads it when the user takes the camera, and moves the camera from there. `heading` grows with time (`rem_euclid(360.0)` keeps it between 0 and 360), and `y` grows until it has risen `MAX_RISE` meters.

The sample measures time with X-Plane's clock dataref, `sim/time/total_running_time_sec`, from the moment it took the camera.

## Placing the Camera near the Aircraft

To put the camera somewhere in the world, such as beside the aircraft, convert latitude, longitude and elevation to local coordinates with `world_to_local_coordinates`:

```rust,ignore
/// About 110 m, as a change in latitude (a degree of latitude is about 111 km).
const NORTH_OFFSET_DEG: f64 = 0.001;

/// A camera 110 m north of the aircraft, at its altitude, looking south at it.
fn beside_aircraft(
    lat: &DataRefDouble,
    lon: &DataRefDouble,
    elevation: &DataRefDouble,
) -> CameraPosition {
    let (x, y, z) =
        world_to_local_coordinates(lat.get() + NORTH_OFFSET_DEG, lon.get(), elevation.get());
    CameraPosition {
        x: to_f32(x),
        y: to_f32(y),
        z: to_f32(z),
        heading: 180.0,
        ..CameraPosition::default()
    }
}
```

**`world_to_local_coordinates` gives `f64`s, but `CameraPosition` holds `f32`s.** Rust can narrow an `f64` to an `f32` only with an `as` conversion, which this book's samples otherwise avoid. `as` silently loses precision, or saturates, when a value doesn't fit. Here losing precision is fine, so one small helper does it, says why, and marks it with `#[expect]` so Clippy knows it's on purpose:

```rust,ignore
/// Narrow a local coordinate to the `f32` the camera position holds.
///
/// Rust has no conversion from `f64` to `f32` except `as`. Local coordinates are within a few
/// hundred kilometers of the origin, so an `f32` still keeps them to well under a meter.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the camera position"
)]
fn to_f32(value: f64) -> f32 {
    value as f32
}
```

The library's `ex9_camera_control` does the same.

## Who Has the Camera

```rust,ignore
fn status(handle: Option<&CameraControlHandle>) {
    let mine = handle.is_some_and(CameraControlHandle::is_in_control);
    match is_camera_being_controlled() {
        Some(duration) => log!("camera: controlled ({duration:?}); by us: {mine}\n"),
        None => log!("camera: X-Plane has it\n"),
    }
    let now = read_camera_position();
    log!("camera: at ({}, {}, {}), heading {}\n", now.x, now.y, now.z, now.heading);
}
```

- `is_camera_being_controlled()` gives `Some(duration)` if any plugin controls the camera, or `None`. The [SDK](./Glossary.md#sdk) can't say which plugin.
- `dont_control_camera()` gives the camera back without dropping a handle. The SDK warns against calling it unless you have the camera, so prefer dropping your handle. That gives the camera back only if you still have it.

## Dropping the Handle

The sample drops the handle in `plugin_stop`, so X-Plane has its camera back when the plugin stops. Don't drop it inside its own callback. Return `false` instead. Dropping it there gives the camera back, but the callback is leaked (kept in memory for good) rather than freed while it's running. Create and drop the handle on the [main thread](./Glossary.md#main-thread).

## What Hasn't Been Tried

`ex9_camera_control` has been run in X-Plane 12.4.4 on macOS. This chapter's sample and fragments have been compiled, not run.
