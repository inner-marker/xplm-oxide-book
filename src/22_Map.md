# Map

X-Plane's map window shows airports, navaids, weather and the aircraft, in layers the user turns on and off. A plugin can add layers of its own, with icons and text labels, drawn wherever a latitude and longitude falls on the map.

All of this works on any X-Plane 12. The library's matching example is [`ex18_map_trail`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex18_map_trail.rs), a breadcrumb trail of the aircraft's path, with icons and labels.

## The Code

This plugin labels the aircraft with its altitude:

```rust,no_run
use xplm_oxide::prelude::*;

/// The layer's name: its checkbox in the map's layer list says this.
const LAYER_NAME: &str = "Aircraft altitude";
/// How far below the aircraft the label goes, in user interface units (boxels), so it doesn't
/// cover X-Plane's own aircraft icon.
const LABEL_OFFSET: f32 = 20.0;
const FEET_PER_METRE: f64 = 3.280_84;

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
    let text = format!("{:.0} ft", aircraft.elevation.get() * FEET_PER_METRE);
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
```

Open X-Plane's map window. Below the aircraft is its altitude in feet, kept up to date as you fly. The map's layer list has an **Aircraft altitude** checkbox that hides and shows it.

## Maps and Layers

X-Plane has two maps a plugin can draw on:

| `MapId` | Is |
| --- | --- |
| `UserInterface` | The map window. |
| `Ios` | The instructor operator station's map. |

A layer belongs to one map. `MapLayerSpec::new(map, layer_type, name)` describes it:

- **`MapLayerType`** is `Fill` for a layer that covers much of the map, like weather or terrain, or `Markings` for one that marks places, like the sample's. Every fill layer is drawn under every markings layer.
- **`name`** is the layer's name, shown by its checkbox.
- **`show_ui_toggle(true)`** gives it a checkbox in the map's layer list. Without one, the user can't hide it.
- **The [closures](./Glossary.md#closure)** that draw it are `on_labels`, `on_icons` and `on_prepare_cache` (below).

The sample's label closure is a `move` closure. It takes ownership of `aircraft`, the [datarefs](./Glossary.md#dataref) it reads, so it needs nothing from the [plugin struct](./Glossary.md#plugin-struct). X-Plane calls it while it draws the map. A closure that needs data the plugin changes can share it with an `Rc<RefCell<…>>`, as `ex18_map_trail` does with its trail (see [Rc and Cell](./Glossary.md#rc-and-cell)).

### When Maps Exist

**A layer can be created only in a map X-Plane has created,** and the [SDK](./Glossary.md#sdk) doesn't say when that is. This is what X-Plane 12.4.4 was seen to do ([SDK discrepancy 8](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#8-a-map-exists-while-its-window-is-closed)):

- The map window's map doesn't exist until the window is **first opened**, so it doesn't exist when your plugin starts.
- After that, it stays for the session, through closing and reopening the window, a new flight, a change of aircraft and a scenery reload.
- The instructor station's map doesn't exist until the IOS is opened. What happens to it after that hasn't been checked.

If X-Plane destroys a map, it deletes every layer in it.

So the sample ends with **`keep_in()`**. It creates the layer now if the map exists, and again every time X-Plane creates the map. It returns a `KeptMapLayer`. Hold on to it, as the sample does in `self.layer`. Dropping it removes the layer and stops re-creating it. `is_shown()` says whether the layer is in its map right now.

To create a layer once, only if the map exists, use `MapLayer::create`:

```rust,ignore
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
```

It returns `MapError::MapNotCreated` if the map doesn't exist (without asking X-Plane), or `MapError::CreateFailed` if X-Plane refuses. Dropping the `MapLayer` destroys the layer. `is_alive()` turns `false` if X-Plane deletes it with its map. Dropping it then does nothing.

`on_map_created` runs a closure each time X-Plane creates a map, with which one. It's the SDK's hook underneath `keep_in`. There's one such closure per plugin. Calling it again replaces the last one, and the SDK has no way to remove it.

```rust,ignore
/// Log each map X-Plane creates.
fn log_map_creation() {
    on_map_created(|map| log!("map: X-Plane created the {map:?} map\n"));
}
```

## Drawing Labels

```rust,ignore
/// The label closure: the altitude, just below the aircraft.
fn draw_altitude(map: &mut MapLabels<'_>, aircraft: &Aircraft) {
    let (x, y) = map
        .view
        .projection
        .project(aircraft.latitude.get(), aircraft.longitude.get());
    // Map units per boxel, so the offset is the same on screen at every zoom.
    let below = y - LABEL_OFFSET * map.view.map_units_per_ui_unit;
    let text = format!("{:.0} ft", aircraft.elevation.get() * FEET_PER_METRE);
    // Upright on the screen, however the map is turned.
    if let Err(err) = map.draw_label(&text, (x, below), MapLayerOrientation::Ui, 0.0) {
        log!("map: couldn't draw the label: {err}\n");
    }
}
```

The label closure gets a `MapLabels`, the only place labels can be drawn. Its `view` (a `MapLayerView`) says what the map is showing:

| Field | Is |
| --- | --- |
| `projection` | Turns latitude and longitude into map coordinates, and back (below). |
| `map_units_per_ui_unit` | How many map units one [boxel](./Glossary.md#boxel) is. |
| `bounds` | The part of the map that's visible, in map units (`left`, `top`, `right`, `bottom`). |
| `zoom_ratio` | 0 with the whole map visible, and negative zoomed out beyond it. The more zoomed in, the higher. |
| `style` | The map style the user picked (`MapStyle`: `VfrSectional`, `IfrLowEnroute`, `IfrHighEnroute`), or `None` for one the library doesn't know. |

`draw_label(text, at, orientation, rotation_degrees)` draws `text` centered on `at`, in map coordinates. It returns `MapError::ContainsNul` if the text has a NUL byte (`\0`), which can't be passed to X-Plane.

**Map units aren't screen units.** To keep something the same size on screen at every zoom, multiply a size in boxels by `map_units_per_ui_unit`, as the sample does with its offset. Map y points up, so subtracting moves the label down. The SDK doesn't say so, but `ex18_map_trail` showed it.

**`MapLayerOrientation`** says what the rotation is relative to:

- `Ui` is relative to the screen. 0° is upright, whatever the map does. The sample's label is always upright.
- `Map` is relative to the map. 0° is the map's up, and turns as the map turns. The map's up isn't always north (see below).

### The Projection

| `MapProjection` method | Gives |
| --- | --- |
| `project(latitude, longitude)` | Map coordinates `(x, y)` of a point, in degrees. |
| `unproject(x, y)` | The latitude and longitude, in degrees, at map coordinates. |
| `scale_meter(x, y)` | How many map units one meter is, at that point. |
| `north_heading(x, y)` | The direction of true north there, in degrees clockwise from the map's up. |

**The projection is valid only during the closure's call.** The map can move between calls, so the types don't let you keep it. Work out map coordinates each time you draw.

```rust,ignore
/// How many map units a nautical mile is, at a point.
fn one_nautical_mile(view: &MapLayerView<'_>, at: (f32, f32)) -> f32 {
    const METRES_PER_NM: f32 = 1_852.0;
    METRES_PER_NM * view.projection.scale_meter(at.0, at.1)
}
```

## Drawing Icons

Icons come from an **icon sheet**, a PNG file divided into a grid of equal cells, one icon in each. `IconSheet::new(path, columns, rows)` describes it. X-Plane loads it once, and keeps it while it's drawn.

**The path is relative to the X-Plane folder,** because X-Plane opens the file itself. A sheet in the plugin's `assets/` folder (see [the appendix](./Appendix_Building_and_Shipping.md#assets)) gets its full path from `plugin_folder()`, then the relative one from `FilePathUtilities::xplane_relative_path`:

```rust,ignore
/// The icon sheet, `<plugin folder>/assets/icons.png`: a 2 × 1 grid, a dot and an arrow
/// pointing up.
const SHEET_COLUMNS: u16 = 2;
const SHEET_ROWS: u16 = 1;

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
```

Then `on_icons` gets a `MapIcons`, with the same `view`, and draws a cell with `draw_icon(sheet, placement)`:

```rust,ignore
const ARROW_COLUMN: u16 = 1;
/// The arrow's width on screen, in user interface units (boxels).
const ARROW_WIDTH: f32 = 22.0;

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
```

`IconPlacement` gives the cell (`column` from the left, **`row` from the bottom**), the center `at`, the `orientation` and `rotation_degrees`, and the `width` in map units. The height follows the cell's shape.

The arrow is drawn with `MapLayerOrientation::Map`, so it turns with the map. Its rotation is the heading plus `north_heading`, the angle from the map's up to north, so it points the right way however the map is turned.

An `IconSheet` can be cloned, so each map's layer can have its own:

```rust,ignore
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
```

## Preparing Ahead

`on_prepare_cache` runs each time the map's whole area changes (when new scenery loads, for one), rather than every time it draws. Its `MapCache` has `total_bounds`, the most the map will show until the next call, and a `projection` that stays the same until then. It's the place to work out, once, anything the drawing needs, such as which of many points fall on the map:

```rust,ignore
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
```

## What Isn't Wrapped

X-Plane's OpenGL drawing [callback](./Glossary.md#callback) for map layers isn't wrapped, because the library doesn't do OpenGL drawing. Every map call must be made on the [main thread](./Glossary.md#main-thread).

## What Hasn't Been Tried

`ex18_map_trail` and the test bench have been run in X-Plane 12.4.4 on macOS. They showed icons and labels in the map window, a fixed size on screen as the map zooms, the checkbox, an arrow that points along the track with the map turned, and the map's lifetime above. The IOS map's lifetime after it's opened hasn't been checked. This chapter's sample and fragments have been compiled, not run.
