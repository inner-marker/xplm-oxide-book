// Chapter 9, Windows. Like parts of `ex21_windows` and `ex12_panel_graphics` in xplm-oxide.
use std::path::Path;

use xplm_oxide::prelude::*;

/// X-Plane's indicated airspeed, in knots (a float).
const AIRSPEED_DATAREF: &str = "sim/flightmodel/position/indicated_airspeed";

/// The window's size, in boxels.
const WIDTH: i32 = 200;
const HEIGHT: i32 = 60;
/// How far the window starts from the top-left corner of the screen, in boxels.
const MARGIN: i32 = 50;

/// The text's size in pixels, and where its baseline is, from the window's bottom edge.
const TEXT_SIZE: f32 = 24.0;
const TEXT_BASELINE: f32 = 22.0;

/// A dark grey, slightly see-through.
const BACKGROUND: Color = Color::from_rgba8(30, 30, 30, 220);

#[xplm_plugin(
    name = "Windows Plugin in Rust",
    signature = "com.example.windows",
    description = "A window showing the airspeed. Shift+F8 shows and hides it.",
    new = WindowsPlugin::new,
)]
pub struct WindowsPlugin {
    /// The hot key. Its closure uses the window, so it's dropped first.
    hot_key: Option<HotKey>,
    window: Option<Window>,
}

impl WindowsPlugin {
    fn new() -> Self {
        Self {
            hot_key: None,
            window: None,
        }
    }
}

/// Load X-Plane's own font. Fonts must be made before the draw callback, never inside it.
fn load_font() -> Result<Font, FontError> {
    let mut font = Font::new(CharSet::Ascii)?;
    let path = Path::new(&FilePathUtilities::new().get_system_path())
        .join("Resources")
        .join("fonts")
        .join("DejaVuSans.ttf");
    font.add_face(&path)?;
    Ok(font)
}

/// Where the window starts: near the top-left corner of X-Plane's screen.
fn starting_rect() -> Rect {
    let screen = get_screen_bounds_global();
    let left = screen.left.saturating_add(MARGIN);
    let top = screen.top.saturating_sub(MARGIN);
    // Y grows upward, so the bottom is below the top.
    Rect::new(left, top, left.saturating_add(WIDTH), top.saturating_sub(HEIGHT))
}

/// A size in boxels as the `f32` Panel Graphics uses.
fn px(boxels: i32) -> f32 {
    f32::from(i16::try_from(boxels).unwrap_or(0))
}

/// Draw the window: a background, and the airspeed. Called every frame it's visible.
fn draw(window: WindowRef, font: &Font, airspeed: &DataRefFloat) -> Result<(), String> {
    // Draw in window-local coordinates: (0, 0) is the window's bottom-left corner.
    let _local = TransformScope::window_local(window);
    let size = window.geometry();
    let (width, height) = (px(size.width().unwrap_or(0)), px(size.height().unwrap_or(0)));

    polygon(
        BACKGROUND,
        &[
            Vertex::new(0.0, 0.0),
            Vertex::new(width, 0.0),
            Vertex::new(width, height),
            Vertex::new(0.0, height),
        ],
    )
    .map_err(|err| err.to_string())?;

    let text = format!("{:.0} kt", airspeed.get());
    font.draw_string(Color::WHITE, TEXT_SIZE, width / 2.0, TEXT_BASELINE, &text, Justification::Center)
        .map_err(|err| err.to_string())
}

/// Create the window. The font and the dataref move into its draw callback.
fn create_window(font: Font, airspeed: DataRefFloat) -> Result<Window, WindowError> {
    let options = WindowOptions::new("Airspeed", starting_rect());
    // Log only the first drawing error: the draw callback runs every frame.
    let mut reported = false;
    let callbacks = WindowCallbacks::new(move |window| {
        if let Err(err) = draw(window, &font, &airspeed)
            && !reported
        {
            log!("windows: couldn't draw: {err}\n");
            reported = true;
        }
    })
    // Take clicks inside the window, so they don't reach the cockpit behind it.
    .on_mouse_click(|_window, _x, _y, _status| true);

    Window::create(&options, callbacks)
}

impl Plugin for WindowsPlugin {
    fn plugin_start(&mut self) {
        let airspeed = match DataRefFloat::find(AIRSPEED_DATAREF) {
            Ok(dataref) => dataref,
            Err(err) => {
                log!("windows: couldn't find {AIRSPEED_DATAREF}: {err}\n");
                return;
            }
        };
        let font = match load_font() {
            Ok(font) => font,
            Err(err) => {
                log!("windows: couldn't load the font: {err}\n");
                return;
            }
        };
        let window = match create_window(font, airspeed) {
            Ok(window) => window,
            Err(err) => {
                log!("windows: couldn't create the window: {err}\n");
                return;
            }
        };

        // The hot key's closure keeps a copy of the window's handle.
        let window_ref = *window;
        // `DOWN`: fire once when the key goes down (SDK discrepancy 20).
        match HotKey::register(
            VirtualKey::F8,
            KeyFlags::SHIFT | KeyFlags::DOWN,
            "Show or hide the airspeed window",
            move || window_ref.set_visible(!window_ref.is_visible()),
        ) {
            Ok(hot_key) => self.hot_key = Some(hot_key),
            Err(err) => log!("windows: couldn't register the hot key: {err}\n"),
        }
        self.window = Some(window);
    }

    fn plugin_stop(&mut self) {
        // The hot key first: its closure uses the window.
        self.hot_key = None;
        self.window = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
