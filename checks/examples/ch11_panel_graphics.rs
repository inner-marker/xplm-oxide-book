// Chapter 11, Panel Graphics. Like `ex12_panel_graphics` in xplm-oxide.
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
