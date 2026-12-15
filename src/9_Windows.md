# Windows

A window is a box of your own on X-Plane's screen, such as an instrument readout, a checklist or a control panel. This chapter makes a small window that shows the aircraft's airspeed, with a key that shows and hides it.

It builds on the [Datarefs](./4_Datarefs.md) and [Plugin State and Messages](./7_Plugin_State_and_Messages.md) chapters. The library's matching examples are [`ex21_windows`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex21_windows.rs), which shows every window feature from a menu, and [`ex12_panel_graphics`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex12_panel_graphics.rs), which draws an airspeed gauge in one.

**Windows need X-Plane 12.4.4** (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default). They draw with [Panel Graphics](./Glossary.md#panel-graphics), X-Plane's drawing API, new in 12.4.4. `xplm-oxide` doesn't wrap the older OpenGL drawing. [Hot keys](./Glossary.md#hot-key) and [key sniffers](./Glossary.md#key-sniffer), at the end of this chapter, work on any X-Plane 12.

## The Code

```rust,no_run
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

/// A dark gray, slightly see-through.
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
```

In X-Plane, a dark box with the airspeed (`0 kt` on the ground) appears near the top-left corner. **Shift+F8** hides it, and shows it again. You can drag it by its frame, like X-Plane's own windows.

## Where a Window Goes

```rust,ignore
let screen = get_screen_bounds_global();
let left = screen.left.saturating_add(MARGIN);
let top = screen.top.saturating_sub(MARGIN);
// Y grows upward, so the bottom is below the top.
Rect::new(left, top, left.saturating_add(WIDTH), top.saturating_sub(HEIGHT))
```

A window's position and size are a `Rect`, made with `Rect::new(left, top, right, bottom)`. Two things about the numbers:

- **They're in boxels**, X-Plane's unit for its user interface. A [boxel](./Glossary.md#boxel) is a pixel at 100% interface scale. If the user sets X-Plane's interface to 200%, a boxel is two pixels wide. So a window keeps its size relative to X-Plane's own windows.
- **Y grows upward**, so `top` is larger than `bottom`. They're "global desktop" coordinates, which cover all of X-Plane's screens, and don't start at `(0, 0)`. `get_screen_bounds_global()` gives the main screen's `Rect`, so place windows relative to it.

`rect.width()` and `rect.height()` return `Option<i32>` (`None` if the result would overflow).

## Creating a Window

```rust,ignore
let options = WindowOptions::new("Airspeed", starting_rect());
// ...
Window::create(&options, callbacks)
```

`WindowOptions::new(title, rect)` sets the title and the `Rect`, and defaults for the rest. They're public fields, so change any of them before `Window::create`:

| Field | Default | Choices |
| --- | --- | --- |
| `visible` | `true` | Whether it starts visible. |
| `decoration` | `WindowDecoration::RoundRectangle` | `RoundRectangle` (X-Plane's frame and title bar, which the user can drag and resize), `None` (no frame), `SelfDecorated` and `SelfDecoratedResizable` (you draw the frame). |
| `layer` | `WindowLayer::FloatingWindows` | `FloatingWindows` (with X-Plane's own windows), `FlightOverlay` (below them, over the 3D view), `Modal` (in front, taking all input), `GrowlNotifications` (in front of everything, for brief notices). |

`Window::create(&options, callbacks)` returns `Result<Window, WindowError>`. The `Window` is the [handle](./Glossary.md#handle). The window exists while you keep it, and dropping it destroys the window.

## Callbacks

```rust,ignore
let callbacks = WindowCallbacks::new(move |window| {
    // ... draw
})
// Take clicks inside the window, so they don't reach the cockpit behind it.
.on_mouse_click(|_window, _x, _y, _status| true);
```

A window's [callbacks](./Glossary.md#callback) go in a `WindowCallbacks`. `WindowCallbacks::new` takes the draw callback, which every window needs. The others are optional, added with methods:

| Method | Called when | Returns |
| --- | --- | --- |
| `new(draw)` | Every frame the window is visible. | Nothing. |
| `on_mouse_click(callback)` | The mouse is pressed in the window, dragged, or released. Gets the position (global boxels) and a `MouseStatus` (`Down`, `Drag` or `Up`). | `true` if the window took the click. |
| `on_right_click(callback)` | The same, for the right button. | `true` if taken. |
| `on_mouse_wheel(callback)` | The mouse wheel turns over the window. Gets a `MouseWheel`. | `true` if taken. |
| `on_cursor(callback)` | X-Plane asks which cursor to show over the window. | A `CursorStatus`. |
| `on_key(callback)` | A key is pressed while the window has the keyboard, or the window loses the keyboard (see [The Keyboard](#the-keyboard)). Gets a `KeyEvent`. | Nothing. |
| `on_touch(callback)` | A touch zone you drew is clicked (see [Touch Zones](./11_Panel_Graphics.md#touch-zones)). Gets a `TouchEvent`. | Nothing. |

Every callback but `on_touch` gets a `WindowRef` for the window, first. A click or wheel callback that returns `false` lets the event go through to whatever is behind the window. So does leaving the callback out.

**A panic in a window callback counts as not handling the event.** The panic is caught and logged. If X-Plane calls one of a window's callbacks while another of the same window's callbacks is still running, the second call is skipped.

## Drawing

```rust,ignore
// Draw in window-local coordinates: (0, 0) is the window's bottom-left corner.
let _local = TransformScope::window_local(window);
```

The draw callback draws the whole window, every frame. X-Plane doesn't keep the last frame's drawing. Draw with Panel Graphics, which [its own chapter](./11_Panel_Graphics.md) covers in full. A window needs only a little of it:

- **`TransformScope::window_local(window)`** moves the origin to the window's bottom-left corner, so you draw from `(0, 0)` to `(width, height)`. Without it, `(0, 0)` is the bottom-left of X-Plane's whole desktop, not of the window ([SDK discrepancy 13](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#13-panel-graphics-origin-in-a-windows-draw-callback)). It lasts until the value is dropped, at the end of the function, so keep it in a named variable (`_local`, not `_`, which drops it straight away).
- **`polygon(color, &vertices)`** fills a shape. Its corners are `Vertex::new(x, y)`, in `f32`.
- **`font.draw_string(color, size, x, y, text, justification)`** draws text with its baseline at `(x, y)`. `Justification::Center` centers it on `x`.

Drawing calls return a `Result`. The sample's `draw` function returns the first error, and the draw callback logs it once, not every frame.

**Make fonts outside the draw callback.** X-Plane forbids creating or destroying a font inside a draw callback, and logs a violation if you do. The sample loads the font in `plugin_start` and moves it into the draw [closure](./Glossary.md#closure), so it lives as long as the window and is dropped with it, in `plugin_stop`. X-Plane's own font is `Resources/fonts/DejaVuSans.ttf`, in the X-Plane folder.

**Draw only in the draw callback.** Panel Graphics calls do nothing useful anywhere else.

## Reaching the Plugin Struct

The window callbacks have no `*_plugin_fn` helper. The sample doesn't need one. Its draw closure owns everything it uses (the font and the [dataref](./Glossary.md#dataref)), moved in with `move`.

When a callback does need the [plugin struct](./Glossary.md#plugin-struct), call [`with_state`](./Glossary.md#with_state) and handle `StateError::Busy`, as in the [Plugin State and Messages](./7_Plugin_State_and_Messages.md#reaching-the-plugin-struct) chapter:

```rust,ignore
.on_mouse_click(|_window, x, y, status| {
    if status == MouseStatus::Down {
        let counted = MyPlugin::with_state(|plugin| {
            plugin.clicks = plugin.clicks.saturating_add(1);
            plugin.clicks
        });
        match counted {
            Ok(clicks) => log!("windows: click {clicks} at ({x}, {y})\n"),
            Err(err) => log!("windows: click not counted: {err}\n"),
        }
    }
    true
})
```

## Changing the Window: `WindowRef`

`Window` gives you its methods through `WindowRef`, a small handle that doesn't own the window. You can copy a `WindowRef` (`*window`) into a closure, as the sample does for the hot key. But it's only valid while the `Window` exists, so drop anything that holds a copy first.

| Method | Does |
| --- | --- |
| `is_visible()`, `set_visible(bool)` | Read or set whether it's shown. |
| `geometry()`, `set_geometry(rect)` | Read or set its `Rect`, in boxels. |
| `set_title(title)` | Change the title. |
| `bring_to_front()`, `is_in_front()` | Bring it in front of other windows in its layer. Only your plugin's own windows. |
| `take_keyboard_focus()`, `has_keyboard_focus()` | Take the keyboard (see below). |
| `set_positioning_mode(mode, monitor)` | Where it goes, one of `Free` (normal), `CenterOnMonitor`, `FullScreenOnMonitor`, `FullScreenOnAllMonitors`, `PopOut` or `VR`. `monitor` is `None` for the main one. |
| `is_popped_out()`, `geometry_os()`, `set_geometry_os(rect)` | A popped-out window's position, in the operating system's pixels. |
| `is_in_vr()`, `vr_size()`, `set_vr_size(width, height)` | A window in VR. |
| `set_gravity(gravity)` | How it moves when X-Plane's window is resized. |
| `set_resizing_limits(min, max)` | The smallest and largest size the user can drag it to, in boxels. |

```rust,ignore
// Pop the window out into its own OS window, and back.
window.set_positioning_mode(WindowPositioningMode::PopOut, None);
window.set_positioning_mode(WindowPositioningMode::Free, None);
```

**[Pop-out windows](./Glossary.md#pop-out-window)** become windows of the operating system, which the user can move to another monitor, outside X-Plane's window.

**VR support hasn't been tried with a headset yet.** `WindowPositioningMode::VR` puts the window in the VR world.

**Gravity** says which edges of X-Plane's window yours stays attached to when X-Plane's window is resized. The default, `WindowGravity::TOP_LEFT`, keeps it the same distance from the top-left corner. It acts only when X-Plane's window changes size.

## Screens and Monitors

| Function | Returns |
| --- | --- |
| `get_screen_bounds_global()` | The main screen's `Rect`, in global boxels. |
| `monitors_global()` | Each monitor X-Plane is full-screen on, as a `Monitor` (`index` and `bounds`) in boxels. Empty if X-Plane runs in a window. |
| `monitors_os()` | Every monitor, in the operating system's pixels. |
| `get_screen_size()` | X-Plane's main window size, in pixels. |
| `get_mouse_location_global()` | The mouse position, in global boxels. |

## The Keyboard

Keys go to X-Plane (as its key [commands](./Glossary.md#command)), unless a window has the **[keyboard focus](./Glossary.md#keyboard-focus)**. Then they go to that window's `on_key` callback instead, and X-Plane's key commands don't work. Take the focus only while the user is typing, and give it back with `release_keyboard_focus()`.

```rust,ignore
.on_key(|_window, key| {
    if key.flags.contains(KeyFlags::DOWN) {
        log!("windows: key {:?}\n", key.virtual_key);
    }
})
```

A `KeyEvent` has the character (`key`, a byte), the key itself (`virtual_key`, an `Option<VirtualKey>` such as `Some(VirtualKey::F8)`), `flags`, a `KeyFlags`, and `losing_focus`. When `losing_focus` is `true`, the window has just lost the keyboard and the other fields carry no key. The flags are:

- `KeyFlags::DOWN` when the key goes down, and `KeyFlags::UP` when it comes up. Repeats while a key is held have neither.
- `KeyFlags::SHIFT`, `KeyFlags::OPTION` and `KeyFlags::CONTROL` for the modifier keys.

**On macOS, the Command key is reported as `CONTROL`** ([SDK discrepancy 9](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#9-xplm_controlflag-is-the-command-key-on-macos)).

**Mouse events carry no modifier keys.** To know whether Shift was held during a click, ask with `get_modifier_keys()`.

### Hot Keys

```rust,ignore
match HotKey::register(
    VirtualKey::F8,
    KeyFlags::SHIFT | KeyFlags::DOWN,
    "Show or hide the airspeed window",
    move || window_ref.set_visible(!window_ref.is_visible()),
) {
    // ...
}
```

A **hot key** runs a closure when a key combination is pressed, whichever window has the keyboard. `HotKey::register(key, flags, description, closure)` returns a `HotKey` handle. Dropping it unregisters the hot key.

**Include `KeyFlags::DOWN` in the flags.** X-Plane compares the flags with the whole key event, including whether the key went down or up. With `KeyFlags::SHIFT` alone, the hot key fires only on the repeats X-Plane sends while the key is held, so a quick press does nothing ([SDK discrepancy 20](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#20-a-hot-keys-flags-must-include-xplm_downflag)).

The user can't see or change your hot key in X-Plane's keyboard settings, which list commands only. For a key the user can choose, [create a command](./5_Commands.md#creating-a-command) instead, and let them assign a key to it.

### Key Sniffers

A **key sniffer** sees every key press before X-Plane acts on it, and can stop it:

```rust,ignore
match KeySniffer::register(SniffOrder::AfterWindows, |key| {
    if key.flags.contains(KeyFlags::DOWN) {
        log!("windows: X-Plane got key {:?}\n", key.virtual_key);
    }
    SniffResult::PassOn
}) {
    Ok(sniffer) => self.sniffer = Some(sniffer),
    Err(err) => log!("windows: couldn't register the key sniffer: {err}\n"),
}
```

`SniffOrder::AfterWindows` sees only keys that no window took. `BeforeWindows` sees every key first, even those typed into a window that has the keyboard. The [SDK](./Glossary.md#sdk) says to almost always sniff after the windows. The closure gets a `SniffedKey`, with the same `key`, `flags` and `virtual_key` as a `KeyEvent`. Return `SniffResult::PassOn` to let the key through, or `SniffResult::Consume` to stop it. Stopping keys takes them away from X-Plane and other plugins, so do it rarely.

## The Mouse Wheel

`on_mouse_wheel` gets a `MouseWheel`. It has the position, which wheel (`0` vertical, `1` horizontal), and how many clicks it turned.

**Sideways scrolling doesn't work on macOS.** X-Plane 12.4.4 passes sideways scrolling (a trackpad swipe, or Shift + wheel) to plugin windows as the vertical wheel with 0 clicks. Neither the direction nor the amount arrives. A horizontal wheel event never arrives ([SDK discrepancy 12](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#12-mouse-wheel-and-modifiers-in-plugin-windows)). A mouse with a real horizontal wheel, and Windows and Linux, haven't been tried.

## Removing the Window

```rust,ignore
fn plugin_stop(&mut self) {
    // The hot key first: its closure uses the window.
    self.hot_key = None;
    self.window = None;
}
```

Dropping a `Window` destroys it, and dropping a `HotKey` or `KeySniffer` unregisters it. Two rules:

- **Drop what uses a `WindowRef` before the window.** The hot key's closure holds a copy of the window's `WindowRef`, so it goes first. The sample also declares `hot_key` before `window` in the struct, because Rust drops a struct's fields in the order they're declared.
- **Don't drop a window, hot key or key sniffer inside its own callback.** Its callbacks are still running then, so they're leaked rather than freed. Hide the window instead, or drop it later, for example from a [flight loop](./Glossary.md#flight-loop).

So far, windows and keys have been tried in X-Plane only on macOS.
