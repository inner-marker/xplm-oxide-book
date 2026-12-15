# Panel Graphics

[Panel Graphics](./Glossary.md#panel-graphics) is X-Plane's drawing API for plugin windows and cockpit screens. It draws shapes, lines, text and images. [Windows](./9_Windows.md) used a little of it. This chapter covers the rest, around a sample that draws an airspeed gauge.

**Panel Graphics needs X-Plane 12.4.4** (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default). `xplm-oxide` doesn't wrap X-Plane's older OpenGL drawing, so it's the only way to draw with `xplm-oxide`.

The library's matching example is [`ex12_panel_graphics`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex12_panel_graphics.rs).

## The Code

```rust,no_run
use std::cell::Cell;
use std::f32::consts::{FRAC_PI_2, TAU};
use std::path::Path;
use std::rc::Rc;

use xplm_oxide::prelude::*;

/// The aircraft's indicated airspeed, in knots.
const AIRSPEED_DATAREF: &str = "sim/flightmodel/position/indicated_airspeed";

/// The window's starting size, and its distance from the top-left corner of the screen.
const WIDTH: i32 = 240;
const HEIGHT: i32 = 280;
const MARGIN: i32 = 100;

/// The dial: its center and radius, in the gauge's own coordinates (bottom-left is 0, 0).
const CENTER_X: f32 = 120.0;
const CENTER_Y: f32 = 170.0;
const RADIUS: f32 = 100.0;

/// The scale: 0 to 200 knots over three quarters of a circle, with a tick every 20 knots.
const MAX_KNOTS: f32 = 200.0;
const SWEEP_DEGREES: f32 = 270.0;
const TICK_KNOTS: f32 = 20.0;
const TICK_COUNT: u8 = 10;
const TICK_LENGTH: f32 = 12.0;

/// How many straight pieces make up the ring.
const RING_SEGMENTS: u16 = 64;
const LINE_WIDTH: f32 = 2.0;

/// The needle: half its width at the center, and how far short of the ring its tip stops.
const NEEDLE_HALF_WIDTH: f32 = 4.0;
const NEEDLE_GAP: f32 = 8.0;

/// The readout, under the center.
const READOUT_SIZE: f32 = 24.0;
const READOUT_DROP: f32 = 50.0;

/// The units button, and the number its touch zone reports.
const BUTTON: Rect = Rect::new(60, 50, 180, 14);
const BUTTON_TEXT_SIZE: f32 = 14.0;
const BUTTON_TEXT_RAISE: f32 = 6.0;
const UNITS_BUTTON: i32 = 1;

const KNOTS_TO_KMH: f32 = 1.852;

const FACE: Color = Color::from_rgba8(25, 25, 30, 255);
const RING: Color = Color::from_rgba8(200, 200, 210, 255);
const NEEDLE: Color = Color::from_rgba8(255, 170, 0, 255);
const BUTTON_UP: Color = Color::from_rgba8(60, 90, 140, 255);
const BUTTON_DOWN: Color = Color::from_rgba8(100, 140, 200, 255);

#[xplm_plugin(
    name = "Panel Graphics Plugin in Rust",
    signature = "com.example.panel_graphics",
    description = "An airspeed gauge drawn with Panel Graphics.",
    new = GaugePlugin::new,
)]
pub struct GaugePlugin {
    /// The gauge window. Dropping it destroys it, and the font its closure holds.
    window: Option<Window>,
}

impl GaugePlugin {
    fn new() -> Self {
        Self { window: None }
    }

    fn create_window() -> Result<Window, String> {
        let airspeed = DataRefFloat::find(AIRSPEED_DATAREF).map_err(|err| err.to_string())?;
        let font = load_font()?;

        // The draw closure and the touch closure both need the units switch, so they share it.
        let show_kmh = Rc::new(Cell::new(false));
        let show_kmh_for_touch = Rc::clone(&show_kmh);
        let mut reported = false;

        let screen = get_screen_bounds_global();
        let left = screen.left.saturating_add(MARGIN);
        let top = screen.top.saturating_sub(MARGIN);
        let options = WindowOptions::new(
            "Airspeed",
            Rect::new(
                left,
                top,
                left.saturating_add(WIDTH),
                top.saturating_sub(HEIGHT),
            ),
        );

        let callbacks = WindowCallbacks::new(move |window| {
            let result = draw_gauge(window, &font, airspeed.get(), show_kmh.get());
            if let Err(err) = result
                && !reported
            {
                reported = true;
                log!("panel_graphics: drawing failed: {err}\n");
            }
        })
        .on_touch(move |event| {
            if event.identifier == UNITS_BUTTON && event.status == MouseStatus::Down {
                show_kmh_for_touch.set(!show_kmh_for_touch.get());
            }
        });
        Window::create(&options, callbacks).map_err(|err| err.to_string())
    }
}

/// X-Plane's own font. Fonts are made outside draw callbacks.
fn load_font() -> Result<Font, String> {
    let mut font = Font::new(CharSet::Ascii).map_err(|err| err.to_string())?;
    let path = Path::new(&FilePathUtilities::new().get_system_path())
        .join("Resources")
        .join("fonts")
        .join("DejaVuSans.ttf");
    font.add_face(&path).map_err(|err| err.to_string())?;
    Ok(font)
}

/// Draw one frame of the gauge.
fn draw_gauge(window: WindowRef, font: &Font, knots: f32, show_kmh: bool) -> Result<(), String> {
    // From here on, (0, 0) is the window's bottom-left corner.
    let local = TransformScope::window_local(window);

    // The user can resize the window, so read its size every frame, and clip to it.
    let geometry = window.geometry();
    let width = geometry.width().unwrap_or(WIDTH);
    let height = geometry.height().unwrap_or(HEIGHT);
    let _clip =
        ScissorScope::push(Rect::new(0, height, width, 0)).map_err(|err| err.to_string())?;
    let (w, h) = (px(width), px(height));
    polygon(
        FACE,
        &[
            Vertex::new(0.0, 0.0),
            Vertex::new(w, 0.0),
            Vertex::new(w, h),
            Vertex::new(0.0, h),
        ],
    )
    .map_err(|err| err.to_string())?;

    // Keep the gauge at the top of the window: move everything below up by the extra height.
    local.translate(0.0, h - px(HEIGHT));

    draw_dial(font, knots, show_kmh)?;
    draw_button(font, show_kmh)
}

/// The ring, the ticks, the needle and the readout.
fn draw_dial(font: &Font, knots: f32, show_kmh: bool) -> Result<(), String> {
    // The ring: a closed loop through points around the center.
    let ring: Vec<Vertex> = (0..RING_SEGMENTS)
        .map(|step| {
            let angle = TAU * f32::from(step) / f32::from(RING_SEGMENTS);
            point_at(angle, RADIUS)
        })
        .collect();
    lines(LineShape::Loop, RING, Some(LINE_WIDTH), &ring).map_err(|err| err.to_string())?;

    // The ticks: one short line each, so pairs of points (`Segments`).
    let mut ticks = Vec::new();
    for tick in 0..=TICK_COUNT {
        // `needle_degrees` counts from straight up, `point_at` from the right: add a quarter turn.
        let angle = needle_degrees(f32::from(tick) * TICK_KNOTS).to_radians() + FRAC_PI_2;
        ticks.push(point_at(angle, RADIUS - TICK_LENGTH));
        ticks.push(point_at(angle, RADIUS));
    }
    lines(LineShape::Segments, RING, Some(LINE_WIDTH), &ticks).map_err(|err| err.to_string())?;

    // The needle is drawn pointing straight up, inside a rotation. The rotation ends with this
    // block, so nothing after it is turned.
    {
        let turn = TransformScope::push();
        turn.rotate(
            CENTER_X,
            CENTER_Y,
            needle_degrees(knots.clamp(0.0, MAX_KNOTS)),
        );
        let needle = [
            Vertex::new(CENTER_X - NEEDLE_HALF_WIDTH, CENTER_Y),
            Vertex::new(CENTER_X + NEEDLE_HALF_WIDTH, CENTER_Y),
            Vertex::new(CENTER_X, CENTER_Y + RADIUS - NEEDLE_GAP),
        ];
        polygon(NEEDLE, &needle).map_err(|err| err.to_string())?;
    }

    let reading = if show_kmh {
        format!("{:.0} km/h", knots * KNOTS_TO_KMH)
    } else {
        format!("{knots:.0} kt")
    };
    font.draw_string(
        Color::WHITE,
        READOUT_SIZE,
        CENTER_X,
        CENTER_Y - READOUT_DROP,
        &reading,
        Justification::Center,
    )
    .map_err(|err| err.to_string())
}

/// The units button: a touch zone, a rectangle, and a label clipped to it.
fn draw_button(font: &Font, show_kmh: bool) -> Result<(), String> {
    // Declared every frame. `accumulate` says whether the user is pressing it now.
    let pressed = TouchZone::new(TouchAction::Identifier(UNITS_BUTTON), BUTTON)
        .accumulate()
        .map_err(|err| err.to_string())?;

    let (left, top, right, bottom) = (
        px(BUTTON.left),
        px(BUTTON.top),
        px(BUTTON.right),
        px(BUTTON.bottom),
    );
    let color = if pressed { BUTTON_DOWN } else { BUTTON_UP };
    polygon(
        color,
        &[
            Vertex::new(left, bottom),
            Vertex::new(right, bottom),
            Vertex::new(right, top),
            Vertex::new(left, top),
        ],
    )
    .map_err(|err| err.to_string())?;

    // Clip the label to the button (and the window).
    let _clip = ScissorScope::push_intersect(BUTTON).map_err(|err| err.to_string())?;
    let label = if show_kmh { "Show knots" } else { "Show km/h" };
    font.draw_string(
        Color::WHITE,
        BUTTON_TEXT_SIZE,
        f32::midpoint(left, right),
        bottom + BUTTON_TEXT_RAISE,
        label,
        Justification::Center,
    )
    .map_err(|err| err.to_string())
}

/// The point at `angle` radians (counterclockwise from the right) and `distance` from the center.
fn point_at(angle: f32, distance: f32) -> Vertex {
    Vertex::new(
        CENTER_X + distance * angle.cos(),
        CENTER_Y + distance * angle.sin(),
    )
}

/// How far to turn the needle from straight up, in degrees counterclockwise. Zero knots is at the
/// lower left; the needle sweeps clockwise as the speed rises.
fn needle_degrees(knots: f32) -> f32 {
    SWEEP_DEGREES / 2.0 - SWEEP_DEGREES * (knots / MAX_KNOTS)
}

/// A whole number of boxels as an `f32`. Window sizes fit an `i16`, so the fallback never applies.
fn px(value: i32) -> f32 {
    f32::from(i16::try_from(value).unwrap_or(0))
}

impl Plugin for GaugePlugin {
    fn plugin_start(&mut self) {
        match Self::create_window() {
            Ok(window) => self.window = Some(window),
            Err(err) => log!("panel_graphics: couldn't create the window: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.window = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

In X-Plane, a window shows a round dial with a needle at 0 knots, a readout, and a **Show km/h** button. The needle follows the airspeed as you fly. Click the button and the readout switches to kilometers per hour. Make the window smaller, and the gauge is cropped rather than drawn outside it.

## Where Drawing Happens

Panel Graphics calls work only **inside a draw callback**, either a window's ([Windows](./9_Windows.md)) or a cockpit device's ([Avionics Devices](./13_Avionics_Devices.md)). X-Plane calls it every [frame](./Glossary.md#frame) and doesn't keep what you drew, so the [callback](./Glossary.md#callback) draws everything, every time, from the current values. The sample's `draw_gauge` runs every frame and reads the airspeed afresh.

**Make fonts and images outside the draw callback.** X-Plane forbids creating or destroying fonts and texture atlases while drawing, and logs a violation if you do. Make them before (the sample loads its font in `plugin_start`) and keep them until the drawing stops.

**Most drawing calls return a `Result`.** They check for what X-Plane would reject, such as too few corners, an odd number of line ends, or a scissor under a rotation. They return an error rather than passing it on. The sample turns each error into a `String` with `?` and logs only the first one, so a mistake doesn't fill [`Log.txt`](./Glossary.md#logtxt) at 60 lines a second.

## Coordinates

Panel Graphics measures in panel units, with **x to the right and y up**. In a window, a unit is a [boxel](./Glossary.md#boxel). On a cockpit device, it's a pixel ([texel](./Glossary.md#texel)) of its screen.

**In a window, (0, 0) is the bottom-left of X-Plane's whole desktop**, not of the window ([SDK discrepancy 13](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#13-panel-graphics-origin-in-a-windows-draw-callback)). So start a window's drawing with a transform:

| Transform | (0, 0) is | y grows |
| --- | --- | --- |
| `TransformScope::window_local(window)` | the window's bottom-left corner | up |
| `TransformScope::window_top_left(window)` | the window's top-left corner | down |

`window_top_left` suits layouts measured from the top. Text drawn under it comes out upside down, so the sample, which has text, uses `window_local`.

Coordinates are `f32`. Rectangles for scissors and touch zones are a `Rect` of `i32`, `Rect::new(left, top, right, bottom)`, with `top` above `bottom`.

## Colors and Points

```rust,ignore
const NEEDLE: Color = Color::from_rgba8(255, 170, 0, 255);
```

A `Color` has red, green, blue and alpha (opacity) values:

| Make it with | From |
| --- | --- |
| `Color::from_rgba8(r, g, b, a)` | `u8`s, 0 to 255. Usable in a `const`. |
| `Color::rgba(r, g, b, a)` | `f32`s, 0.0 to 1.0. |
| `Color::make(r, g, b, a)` | `f32`s, packed by X-Plane itself. |
| `Color::WHITE`, `BLACK`, `RED`, `GREEN`, `BLUE`, `TRANSPARENT` | Ready-made. |

Points are `Vertex::new(x, y)`. A `ColorVertex::new(x, y, color)` carries its own color, for shading.

## Shapes and Lines

```rust,ignore
fn shapes() -> Result<(), PanelGraphicsError> {
    let (a, b, c, d) = (
        Vertex::new(10.0, 10.0),
        Vertex::new(110.0, 10.0),
        Vertex::new(110.0, 60.0),
        Vertex::new(10.0, 60.0),
    );
    // Two separate lines: a pair of points each.
    lines_with_width(Color::WHITE, WIDTH, &[a, c, b, d])?;
    // A dashed outline.
    lines_stipple(LineShape::Loop, Color::WHITE, DASH, WIDTH, &[a, b, c, d])?;
    // Round line ends, until the end of this draw callback.
    set_line_cap(LineCap::Round);
    // A shape shaded from red at the bottom to blue at the top.
    polygon_colored(&[
        ColorVertex::new(10.0, 10.0, Color::RED),
        ColorVertex::new(110.0, 10.0, Color::RED),
        ColorVertex::new(110.0, 60.0, Color::BLUE),
        ColorVertex::new(10.0, 60.0, Color::BLUE),
    ])?;
    Ok(())
}
```

| Function | Draws |
| --- | --- |
| `polygon(color, &vertices)` | A filled shape, convex only (no dents). Split other shapes into convex pieces. At least 3 points. |
| `polygon_colored(&color_vertices)` | The same, with each corner's color blended across it. |
| `quadstrip(color, &vertices)` / `quadstrip_colored` | A strip of four-sided pieces from pairs of points, such as a ribbon or a thick arc. |
| `lines(shape, color, width, &vertices)` | Lines. `width` is `Some(pixels)`, or `None` for the default. |
| `lines_with_width(color, width, &vertices)` | Separate lines, a pair of points each. |
| `lines_colored(shape, width, &color_vertices)` | Lines shaded between their points. |
| `lines_stipple(shape, color, dash, width, &vertices)` | Dashed lines, with dashes and gaps `dash` pixels long. |

`LineShape` says how the points join:

- `Segments` draws separate lines, one per pair of points (so an even number). The sample's tick marks use it.
- `Strip` draws one line through every point.
- `Loop` draws a strip that closes back to the first point. The sample's ring uses it.

`set_line_cap(LineCap::Round)` (or `Square`) changes the ends of lines until the end of the draw callback. The default is `Butt`, which gives flat ends.

## Transforms

```rust,ignore
fn transforms() -> Result<(), PanelGraphicsError> {
    let scope = TransformScope::push();
    scope.translate(50.0, 20.0);
    scope.scale(2.0, 2.0)?;
    // Everything drawn here is moved and doubled in size, until `scope` is dropped.
    polygon(
        Color::WHITE,
        &[
            Vertex::new(0.0, 0.0),
            Vertex::new(10.0, 0.0),
            Vertex::new(5.0, 10.0),
        ],
    )
}
```

A `TransformScope` moves, sizes or turns everything drawn while it's alive:

| Method | Does |
| --- | --- |
| `TransformScope::push()` | Starts a new transform, on top of the one in force. |
| `translate(dx, dy)` | Moves the origin. |
| `scale(sx, sy)` | Scales. Returns an error for 0. |
| `rotate(cx, cy, degrees)` | Turns around `(cx, cy)`, **counterclockwise**. |

**A transform ends when its scope is dropped.** So keep it in a named variable (not `_`, which drops it straight away). To limit it to a few calls, put them in a block, as the sample does for the needle. The needle is drawn pointing up, then turned, and the rotation ends with the block. Scopes must end in reverse order, which Rust's blocks do for you.

**Scissors and touch zones are refused while a rotation is in force** (`PanelGraphicsError::RotationInEffect`), because they must stay square to the screen. Draw them outside the rotation's block.

## Text

```rust,ignore
fn text(font: &Font) -> Result<(), FontError> {
    let size = 14.0;
    let metrics = font.metrics(size);
    let width = font.measure(size, "1234")?;
    log!(
        "text: line height {}, \"1234\" is {width} wide\n",
        metrics.line_height
    );

    // Digits that don't shift as the number changes: every character 9 pixels wide.
    font.draw_text(
        TextLayout::FixedSpacing(9),
        Color::WHITE,
        size,
        10.0,
        80.0,
        "1234",
        Justification::Left,
    )?;
    // A paragraph wrapped to 200 pixels, going down from y = 60.
    font.draw_text(
        TextLayout::WordWrapped { width: 200 },
        Color::WHITE,
        size,
        10.0,
        60.0,
        "Panel Graphics wraps long text at word boundaries.",
        Justification::Left,
    )?;
    let lines = font.line_count(
        size,
        "Panel Graphics wraps long text at word boundaries.",
        200.0,
    )?;
    log!("text: {lines} lines\n");
    Ok(())
}
```

A `Font` draws text:

1. `Font::new(CharSet::Ascii)` makes a font for a set of characters, one of `Digits`, `Ascii` or `Unicode`.
2. `add_face(&path)` loads a `.ttf` or `.otf` file. Later faces fill in characters the earlier ones lack. Loading a face takes about 16 ms, a whole frame, so do it in `plugin_start`. X-Plane's own font is `Resources/fonts/DejaVuSans.ttf`, in the X-Plane folder.

| Method | Does |
| --- | --- |
| `draw_string(color, size, x, y, text, justification)` | One line. `y` is the **baseline**, the line letters sit on. `Justification::Left`, `Center` or `Right` puts `x` at the start, middle or end. |
| `draw_text(layout, color, size, x, y, text, justification)` | With a `TextLayout`, one of `Normal`, `FixedSpacing(pixels)` (every character the same width, so changing digits don't shift), `WordWrapped { width }` (lines going down from `y`), or `Rotated { degrees }` (**clockwise**). |
| `metrics(size)` | `line_height`, `ascent` (baseline to top) and `descent` (baseline to bottom). |
| `measure(size, text)` | How wide `text` is. |
| `line_count(size, text, width)` | How many lines `text` takes, wrapped to `width`. |
| `fit_forward(size, text, width)`, `fit_reverse(…)` | How many bytes from the start (or end) of `text` fit in `width`, for example to cut text short. |

`size` is the text's height in pixels.

## Images

Images are drawn from a **texture atlas**, a set of images X-Plane packs into one texture. Making one takes two steps, both **outside the draw callback**:

```rust,ignore
fn make_atlas() -> Result<(TextureAtlas, AtlasImage), AtlasError> {
    const W: [u8; 4] = [255, 255, 255, 255];
    const B: [u8; 4] = [0, 0, 0, 255];
    let pixels = [W, B, B, W].concat();
    let mut builder = AtlasBuilder::new()?;
    let checker = builder.add_pixels(&pixels, 2, 2)?;
    Ok((builder.bake(), checker))
}
```

1. Add images to an `AtlasBuilder`. Each add returns an `AtlasImage`, which you keep.
2. `bake()` it into a `TextureAtlas`, which draws them. Adding and drawing are separate types, so you can't add to an atlas you're drawing from.

| Builder method | Adds |
| --- | --- |
| `add_file(&path)` | A PNG file. |
| `add_file_set(&path, cells_x, cells_y)` | A PNG cut into a grid of equal images (an `AtlasImageSet`). `get(x, y)` picks one, counting from the top-left.. |
| `add_pixels(&pixels, width, height)` | Raw pixels, 4 bytes each (red, green, blue, alpha), rows from the top. The fragment's checkerboard needs no file. |
| `add_pixel_set(…)` | Raw pixels cut into a grid. |

Then, in the draw callback:

```rust,ignore
fn draw_image(atlas: &TextureAtlas, checker: AtlasImage) -> Result<(), AtlasError> {
    // At its own size, top-left corner at (10, 50).
    atlas.draw(checker, Color::WHITE, ImageDraw::At { x: 10.0, y: 50.0 })?;
    // Stretched to fill a rectangle.
    atlas.draw(
        checker,
        Color::WHITE,
        ImageDraw::In {
            left: 20.0,
            top: 100.0,
            right: 100.0,
            bottom: 20.0,
        },
    )
}
```

`atlas.draw(image, tint, placement)` multiplies the image by `tint` (`Color::WHITE` leaves it alone). `ImageDraw` places it:

| `ImageDraw` | Draws the image |
| --- | --- |
| `At { x, y }` | At its own size, with its **top-left** corner at `(x, y)`. |
| `In { left, top, right, bottom }` | Stretched to fill the rectangle. |
| `Stretched { left, top, right, bottom }` | Stretched, but with its corners kept at their own size, for buttons and frames ("nine-slice"). |
| `Scaled { panel_x, panel_y, pivot_x, pivot_y, scale_x, scale_y, rotate_cw }` | Scaled and turned **clockwise** around a pivot point, measured from the image's **bottom-left**. |
| `Mesh(&texture_vertices)` | Mapped onto a strip of triangles you describe with `TextureVertex::new(x, y, s, t)`. |

Note that `At` places the image by its top-left corner, while `Scaled`'s pivot counts from the bottom-left. The turning directions differ across the API, too. `TransformScope::rotate` is counterclockwise, while `TextLayout::Rotated` and `ImageDraw::Scaled` are clockwise.

`TextureSource::WeatherRadar1.draw_in(tint, rect)` (or `WeatherRadar2`) draws X-Plane's live weather radar picture, if the aircraft has one.

## Clipping

A **scissor** limits drawing to a rectangle:

```rust,ignore
let _clip =
    ScissorScope::push(Rect::new(0, height, width, 0)).map_err(|err| err.to_string())?;
```

- `ScissorScope::push(rect)` clips to `rect`, in the coordinates in force (the transform applies). The sample clips everything to the window, so a smaller window crops the gauge.
- `ScissorScope::push_intersect(rect)` clips to where `rect` overlaps the clip already in force. The sample clips the button's label to the button, inside the window's clip.
- Like a transform, the clip ends when the scope is dropped. It isn't allowed under a rotation.

A **stencil mask** clips to any shape. You draw the shape into the stencil buffer, then draw only where it's set.

```rust,ignore
fn stencil() -> Result<(), PanelGraphicsError> {
    // Record a diamond-shaped mask in stencil bit 1.
    {
        let _recording = StencilRecorder::begin(1, 1)?;
        polygon(
            Color::WHITE,
            &[
                Vertex::new(50.0, 10.0),
                Vertex::new(90.0, 50.0),
                Vertex::new(50.0, 90.0),
                Vertex::new(10.0, 50.0),
            ],
        )?;
    }
    // Draw only where the mask is set.
    Stencil::use_mask(1, 1)?;
    polygon(
        Color::RED,
        &[
            Vertex::new(0.0, 0.0),
            Vertex::new(100.0, 0.0),
            Vertex::new(100.0, 100.0),
            Vertex::new(0.0, 100.0),
        ],
    )?;
    Stencil::stop()?;
    Stencil::clear()
}
```

- `StencilRecorder::begin(bits, mask)` starts recording. Shapes drawn while it's alive mark the buffer instead of the screen. Dropping it stops recording.
- `Stencil::use_mask(bits, mask)` clips later drawing to the marked pixels. `Stencil::stop()` stops clipping, and `Stencil::clear()` erases all masks (stop first).
- The buffer has 8 bits, so up to 8 masks, one per bit.

## Touch Zones

A touch zone makes part of the drawing clickable:

```rust,ignore
let pressed = TouchZone::new(TouchAction::Identifier(UNITS_BUTTON), BUTTON)
    .accumulate()
    .map_err(|err| err.to_string())?;
```

- **Declare it every frame,** in the draw callback, with the same numbers and under the same transform as the button you draw. X-Plane applies the transform to it.
- `accumulate()` declares it and returns whether the user is pressing it right now, so you can draw the button pressed (the sample's lighter color).
- A later zone wins where zones overlap. Zones aren't allowed under a rotation, or while a retained recording is running.

`TouchAction` says what a click does:

| `TouchAction` | A click |
| --- | --- |
| `Identifier(number)` | Calls the window's `on_touch` callback with a `TouchEvent` carrying `identifier`, `status` (`Down`, `Drag` or `Up`), the position `x` and `y` in the zone's coordinates, how far it moved (`dx`, `dy`), and which `button`. |
| `Command(&command)` | Runs a [command](./Glossary.md#command). No callback needed. |
| `Nothing` | Nothing. It only blocks zones under it. |

```rust,ignore
fn command_button(pause: &Command) -> Result<bool, PanelGraphicsError> {
    // Clicking the zone runs the command; no callback needed.
    TouchZone::new(TouchAction::Command(pause), Rect::new(10, 40, 90, 10)).accumulate()
}
```

The sample's touch callback flips a shared `Cell<bool>`, which the draw callback reads. The two callbacks are separate [closures](./Glossary.md#closure), so they share it through an `Rc`. Both run on the [main thread](./Glossary.md#main-thread), so a `Cell` is enough.

## Retained Drawing

Drawing a lot of fixed detail every frame (a scale with hundreds of marks, say) costs time. A **retained drawing** records it once and replays it cheaply.

```rust,ignore
fn retained(cache: &mut Option<RetainedDrawing>) -> Result<(), PanelGraphicsError> {
    // Record the parts that never change once, then replay them every frame.
    if cache.is_none() {
        let recorder = RetainedRecorder::begin()?;
        polygon(
            Color::BLACK,
            &[
                Vertex::new(0.0, 0.0),
                Vertex::new(100.0, 0.0),
                Vertex::new(100.0, 100.0),
                Vertex::new(0.0, 100.0),
            ],
        )?;
        *cache = Some(recorder.finish()?);
    }
    if let Some(drawing) = cache {
        drawing.draw()?;
    }
    Ok(())
}
```

- `RetainedRecorder::begin()` starts recording. Drawing calls then draw nothing, and are recorded instead. `finish()` returns the `RetainedDrawing`. Dropping the recorder without `finish` throws the recording away.
- You can record anywhere on the main thread, in a draw callback as the fragment does, or outside one, for example in `plugin_enable` or a flight loop. Either way, finish (or drop) the recorder before that same callback returns. X-Plane reports a recording left open, and discards it.
- `drawing.draw()` replays it where the transform in force puts it, as often as you like, in any draw callback.
- Recordings can't nest, and can't hold touch zones. Declare those every frame as usual.
- A recording with scissors or draw calls in it can't be replayed under a rotation. A drawing replayed into another one passes that rule on.

**A retained drawing keeps alive everything it used.** It holds on to every `Font`, `TextureAtlas`, `Texture` and inner `RetainedDrawing` it was recorded with, so you can drop those in any order. X-Plane destroys one only once no drawing uses it.

**Drop retained drawings outside draw callbacks.** If a drawing is the last user of a font or atlas, dropping the drawing destroys that font or atlas too. X-Plane forbids that inside a draw callback, and logs a violation.

## Drawing Another UI Library

Panel Graphics also has the low-level pieces that `xplm-oxide`'s [Dear ImGui](./10_Dear_ImGui.md) support is built on. They're `Texture`, `Mesh`, `DrawCall` and `draw_calls`, which draw triangles from another library's output. You need them only to connect a UI library of your own. The library's docs say how to use them. Three things to know:

- **`draw_calls` doesn't flip y.** Its positions and clip rectangles are in the panel coordinates in force, so call it inside `TransformScope::window_top_left` to pass a UI library's top-left data through unchanged. The SDK 4.4.0 beta header said X-Plane flipped y. The final header agrees with the library ([SDK discrepancy 1](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#1-xplmdrawcalls-coordinates), now fixed in the header).
- **Each clip rectangle is intersected with the scissor in force,** so a draw call can't draw outside a `ScissorScope`.
- **A `Texture` can be created and dropped anywhere,** even inside a draw callback right after drawing with it. X-Plane keeps it until that drawing has been rendered.

## What Hasn't Been Tried

The sample is like `ex12_panel_graphics`, which has been run in X-Plane 12.4.4 on macOS. The sample itself, and the fragments, have been compiled, not run. Panel Graphics hasn't been tried on Windows or Linux.
