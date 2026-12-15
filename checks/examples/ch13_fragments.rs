// Chapter 13, Avionics Devices: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 13 fragments",
    signature = "com.example.ch13-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    pfd: Option<CustomizedAvionics>,
    device: Option<AvionicsDevice>,
    svt: Option<SvtDisplay>,
    map: Option<MapDisplay>,
}

fn customize_pfd() -> Result<CustomizedAvionics, AvionicsError> {
    let callbacks = BuiltInCallbacks::new()
        // After X-Plane draws the PFD: a red square in the screen's bottom-left corner.
        .draw_after(|_pfd| {
            let square = [
                Vertex::new(0.0, 0.0),
                Vertex::new(40.0, 0.0),
                Vertex::new(40.0, 40.0),
                Vertex::new(0.0, 40.0),
            ];
            if let Err(err) = polygon(Color::RED, &square) {
                log!("avionics: {err}\n");
            }
        })
        // Log clicks on the screen, then let X-Plane have them (`false`).
        .on_screen_click(|_pfd, x, y, status| {
            if status == MouseStatus::Down {
                log!("avionics: PFD clicked at ({x}, {y})\n");
            }
            false
        });
    CustomizedAvionics::register(DeviceId::G1000PfdPilot, callbacks)
}

fn replace_pfd() -> BuiltInCallbacks {
    // Draw before X-Plane, and stop X-Plane drawing the screen at all.
    BuiltInCallbacks::new().draw_before(|_pfd| BuiltInDrawing::Suppress)
}

fn built_in_state() {
    if let Some(gns) = AvionicsRef::built_in(DeviceId::Gns430Pilot) {
        log!(
            "avionics: GNS430 brightness {}, pop-up visible {}\n",
            gns.brightness_rheo(),
            gns.is_popup_visible()
        );
        gns.set_popup_visible(true);
    }
}

fn bind_to_object(device: &mut AvionicsDevice) {
    // An OBJ whose screen triangles carry `ATTR_cockpit_device example_speed_display`.
    let Some(path) = plugin_folder()
        .map(|folder| folder.join("assets").join("screen.obj"))
        .and_then(|path| FilePathUtilities::new().xplane_relative_path(&path))
    else {
        return;
    };
    match load_object(&path) {
        Ok(object) => {
            if let Err(err) = device.bind_object(object) {
                log!("avionics: couldn't bind {}: {}\n", path, err.error);
            }
        }
        Err(err) => log!("avionics: couldn't load {path}: {err}\n"),
    }
}

fn vr(device: &AvionicsDevice) {
    device.set_mapped_to_vr(!device.is_mapped_to_vr());
}

fn make_displays() -> Result<(SvtDisplay, MapDisplay), PanelGraphicsError> {
    // Outside draw callbacks. The G1000 PFD uses 14 pixels per degree.
    let svt = SvtDisplay::new(SvtSide::Pilot, 14.0)?;
    let map = MapDisplay::new(SvtSide::Pilot)?;
    Ok((svt, map))
}

fn draw_displays(svt: &SvtDisplay, map: &MapDisplay) {
    // In a device's screen callback, in screen texels.
    svt.draw_in(SvtFeatures::ALL_LAYERS, Rect::new(0, 160, 240, 0), None);
    let view = MapView {
        layers: MapDisplayLayers::TERRAIN | MapDisplayLayers::WATER,
        rect: Rect::new(0, 160, 240, 0),
    };
    map.draw_in(&view, None);
    // Where KSEA is on that map, to draw a symbol there.
    if let Some((x, y)) = map.project(&view, None, 47.449, -122.309) {
        log!("avionics: KSEA is at ({x}, {y})\n");
    }
}

impl Plugin for MyPlugin {
    fn plugin_enable(&mut self) {
        match customize_pfd() {
            Ok(pfd) => self.pfd = Some(pfd),
            Err(err) => log!("avionics: {err}\n"),
        }
        let _replace = replace_pfd();
        built_in_state();
        match make_displays() {
            Ok((svt, map)) => {
                self.svt = Some(svt);
                self.map = Some(map);
            }
            Err(err) => log!("avionics: {err}\n"),
        }
        let options = DeviceOptions::new("example_fragments", "Fragments", (240, 160));
        let callbacks = DeviceCallbacks::new(|_device| {
            MyPlugin::with_state(|plugin| {
                if let (Some(svt), Some(map)) = (&plugin.svt, &plugin.map) {
                    draw_displays(svt, map);
                }
            })
            .unwrap_or(());
        });
        match AvionicsDevice::create(&options, callbacks) {
            Ok(mut device) => {
                bind_to_object(&mut device);
                vr(&device);
                self.device = Some(device);
            }
            Err(err) => log!("avionics: {err}\n"),
        }
    }

    fn plugin_disable(&mut self) {
        self.device = None;
        self.pfd = None;
        self.svt = None;
        self.map = None;
    }

    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
