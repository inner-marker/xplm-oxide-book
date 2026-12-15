// Chapter 23, 3D Objects: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 23 fragments",
    signature = "com.example.ch23-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    sign: Option<ObjectRef>,
    spin: Option<DataRefFloat>,
    instances: Vec<Instance>,
}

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

impl MyPlugin {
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
}

/// The sign's custom dataref, which turns it: registered before the sign is loaded, or
/// X-Plane turns off the animation that uses it.
const SPIN: &str = "example/sign/spin";

impl MyPlugin {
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
}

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

/// Where a latitude, longitude and elevation is in local coordinates now, and back.
fn round_trip(latitude: f64, longitude: f64, elevation_m: f64) {
    let (x, y, z) = world_to_local_coordinates(latitude, longitude, elevation_m);
    let (back_lat, back_lon, back_elev) = local_to_world_coordinates(x, y, z);
    log!("objects: ({x:.1}, {y:.1}, {z:.1}) is {back_lat:.5}, {back_lon:.5}, {back_elev:.1} m\n");
}

/// The magnetic variation somewhere: how far magnetic north is from true north, in degrees.
fn variation_at_ksea() {
    let variation = get_magnetic_variation(47.449, -122.309);
    log!("objects: the variation at KSEA is {variation:.1}°\n");
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        self.load_animated_sign();
    }
    fn plugin_stop(&mut self) {}

    fn plugin_enable(&mut self) {
        Self::load_sign_later("Resources/plugins/Example/assets/sign.obj");
        if let Err(err) = self.two_signs(0.0, 0.0, 0.0) {
            log!("objects: {err}\n");
        }
        if let Some(chock) = library_chock(47.449, -122.309) {
            match wingtip_cones(&chock) {
                Ok(instance) => self.instances.push(instance),
                Err(err) => log!("objects: {err}\n"),
            }
        }
        round_trip(47.449, -122.309, 100.0);
        variation_at_ksea();
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
