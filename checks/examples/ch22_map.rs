// Chapter 22, Map. Like `ex18_map_trail` in xplm-oxide, smaller: labels only.
use xplm_oxide::prelude::*;

/// The layer's name: its checkbox in the map's layer list says this.
const LAYER_NAME: &str = "Aircraft altitude";
/// How far below the aircraft the label goes, in user interface units (boxels), so it doesn't
/// cover X-Plane's own aircraft icon.
const LABEL_OFFSET: f32 = 20.0;
const FEET_PER_METER: f64 = 3.280_84;

/// The aircraft's position, read by the label closure every time the map draws.
struct Aircraft {
    latitude: DataRefDouble,
    longitude: DataRefDouble,
    /// Meters above sea level.
    elevation: DataRefDouble,
}

impl Aircraft {
    fn find() -> Result<Self, DataRefFindError> {
        Ok(Self {
            latitude: DataRefDouble::find("sim/flightmodel/position/latitude")?,
            longitude: DataRefDouble::find("sim/flightmodel/position/longitude")?,
            elevation: DataRefDouble::find("sim/flightmodel/position/elevation")?,
        })
    }
}

#[xplm_plugin(
    name = "Map Plugin in Rust",
    signature = "com.example.map",
    description = "Labels the aircraft with its altitude on X-Plane's map."
)]
#[derive(Default)]
pub struct MapPlugin {
    /// The layer, kept in the map window's map. Dropping it removes the layer.
    layer: Option<KeptMapLayer>,
}

/// The label closure: the altitude, just below the aircraft.
fn draw_altitude(map: &mut MapLabels<'_>, aircraft: &Aircraft) {
    let (x, y) = map
        .view
        .projection
        .project(aircraft.latitude.get(), aircraft.longitude.get());
    // Map units per boxel, so the offset is the same on screen at every zoom.
    let below = y - LABEL_OFFSET * map.view.map_units_per_ui_unit;
    let text = format!("{:.0} ft", aircraft.elevation.get() * FEET_PER_METER);
    // Upright on the screen, however the map is turned.
    if let Err(err) = map.draw_label(&text, (x, below), MapLayerOrientation::Ui, 0.0) {
        log!("map: couldn't draw the label: {err}\n");
    }
}

impl Plugin for MapPlugin {
    fn plugin_start(&mut self) {
        let aircraft = match Aircraft::find() {
            Ok(aircraft) => aircraft,
            Err(err) => {
                log!("map: couldn't find the aircraft datarefs: {err}\n");
                return;
            }
        };
        // The closure owns the datarefs. X-Plane may not have created the map yet: `keep_in`
        // creates the layer whenever it does.
        let layer = MapLayerSpec::new(MapId::UserInterface, MapLayerType::Markings, LAYER_NAME)
            .show_ui_toggle(true)
            .on_labels(move |map| draw_altitude(map, &aircraft))
            .keep_in();
        self.layer = Some(layer);
    }

    fn plugin_stop(&mut self) {
        self.layer = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
