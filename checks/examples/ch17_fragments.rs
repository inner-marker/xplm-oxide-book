// Chapter 17, Camera: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 17 fragments",
    signature = "com.example.ch17-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    camera: Option<CameraControlHandle>,
}

/// About 110 m, as a change in latitude (a degree of latitude is about 111 km).
const NORTH_OFFSET_DEG: f64 = 0.001;

/// Narrow a local coordinate to the `f32` the camera position holds.
///
/// Rust has no conversion from `f64` to `f32` except `as`. Local coordinates are within a few
/// hundred kilometres of the origin, so an `f32` still keeps them to well under a metre.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the camera position"
)]
fn to_f32(value: f64) -> f32 {
    value as f32
}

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

fn status(handle: Option<&CameraControlHandle>) {
    let mine = handle.is_some_and(CameraControlHandle::is_in_control);
    match is_camera_being_controlled() {
        Some(duration) => log!("camera: controlled ({duration:?}); by us: {mine}\n"),
        None => log!("camera: X-Plane has it\n"),
    }
    let now = read_camera_position();
    log!("camera: at ({}, {}, {}), heading {}\n", now.x, now.y, now.z, now.heading);
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        let finds = (
            DataRefDouble::find("sim/flightmodel/position/latitude"),
            DataRefDouble::find("sim/flightmodel/position/longitude"),
            DataRefDouble::find("sim/flightmodel/position/elevation"),
        );
        if let (Ok(lat), Ok(lon), Ok(elevation)) = finds {
            let _position = beside_aircraft(&lat, &lon, &elevation);
        }
        self.camera = Some(with_closure());
        status(self.camera.as_ref());
    }

    fn plugin_stop(&mut self) {
        self.camera = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
