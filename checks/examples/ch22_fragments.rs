// Chapter 22, Map: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 22 fragments",
    signature = "com.example.ch22-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    layer: Option<MapLayer>,
    kept: Option<KeptMapLayer>,
}

/// The icon sheet, `<plugin folder>/assets/icons.png`: a 2 × 1 grid, a dot and an arrow
/// pointing up.
const SHEET_COLUMNS: u16 = 2;
const SHEET_ROWS: u16 = 1;
const ARROW_COLUMN: u16 = 1;
/// The arrow's width on screen, in user interface units (boxels).
const ARROW_WIDTH: f32 = 22.0;

/// The sheet, by the path relative to the X-Plane folder that X-Plane wants.
fn icon_sheet() -> Option<IconSheet> {
    let path = plugin_folder()?.join("assets").join("icons.png");
    let relative = FilePathUtilities::new().xplane_relative_path(&path)?;
    match IconSheet::new(&relative, SHEET_COLUMNS, SHEET_ROWS) {
        Ok(sheet) => Some(sheet),
        Err(err) => {
            log!("map: {err}\n");
            None
        }
    }
}

/// An arrow at a point, pointing along a true heading.
fn draw_arrow(map: &mut MapIcons<'_>, sheet: &IconSheet, at: (f64, f64), heading_true: f32) {
    let at = map.view.projection.project(at.0, at.1);
    // The map's up isn't always north: add the angle from it to north.
    let rotation = heading_true + map.view.projection.north_heading(at.0, at.1);
    map.draw_icon(
        sheet,
        IconPlacement {
            column: ARROW_COLUMN,
            row: 0, // rows count from the bottom
            at,
            orientation: MapLayerOrientation::Map,
            rotation_degrees: rotation,
            width: ARROW_WIDTH * map.view.map_units_per_ui_unit,
        },
    );
}

/// A layer with icons, kept in both maps' layer lists.
fn arrow_layers(sheet: &IconSheet) -> Vec<KeptMapLayer> {
    [MapId::UserInterface, MapId::Ios]
        .into_iter()
        .map(|map_id| {
            let sheet = sheet.clone();
            MapLayerSpec::new(map_id, MapLayerType::Markings, "Arrow")
                .on_icons(move |map| draw_arrow(map, &sheet, (47.449, -122.309), 160.0))
                .keep_in()
        })
        .collect()
}

/// A layer only if the map exists now; nothing is re-created later.
fn layer_now() -> Option<MapLayer> {
    if !map_exists(MapId::UserInterface) {
        log!("map: the map window hasn't been opened yet\n");
        return None;
    }
    let spec = MapLayerSpec::new(MapId::UserInterface, MapLayerType::Fill, "Once");
    match MapLayer::create(spec) {
        Ok(layer) => Some(layer),
        Err(err) => {
            log!("map: {err}\n");
            None
        }
    }
}

/// Work out once, each time the map's whole area changes, what the drawing needs.
fn with_cache() -> KeptMapLayer {
    MapLayerSpec::new(MapId::UserInterface, MapLayerType::Markings, "Cached")
        .on_prepare_cache(|cache| {
            let area = cache.total_bounds;
            // Latitude and longitude of two opposite corners.
            let corner = cache.projection.unproject(area.left, area.top);
            let opposite = cache.projection.unproject(area.right, area.bottom);
            log!("map: the map can show from {corner:?} to {opposite:?}\n");
        })
        .keep_in()
}

/// How many map units a nautical mile is, at a point.
fn one_nautical_mile(view: &MapLayerView<'_>, at: (f32, f32)) -> f32 {
    const METRES_PER_NM: f32 = 1_852.0;
    METRES_PER_NM * view.projection.scale_meter(at.0, at.1)
}

/// Log each map X-Plane creates.
fn log_map_creation() {
    on_map_created(|map| log!("map: X-Plane created the {map:?} map\n"));
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}

    fn plugin_enable(&mut self) {
        if let Some(sheet) = icon_sheet() {
            drop(arrow_layers(&sheet));
        }
        self.layer = layer_now();
        self.kept = Some(with_cache());
        log_map_creation();
        let _ = MapLayerSpec::new(MapId::UserInterface, MapLayerType::Markings, "Scale")
            .on_labels(|map| {
                let units = one_nautical_mile(&map.view, (0.0, 0.0));
                log!("map: {units}\n");
            });
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
