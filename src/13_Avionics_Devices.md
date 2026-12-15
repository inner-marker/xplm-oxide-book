# Avionics Devices

An [avionics device](./Glossary.md#avionics-device) is a cockpit screen, such as a GPS, a PFD or a CDU. X-Plane draws it on the aircraft's 3D panel, and in a pop-up window the user can move around or pop out. A plugin can draw over X-Plane's own devices, such as the G1000, or create a device of its own, drawn with [Panel Graphics](./11_Panel_Graphics.md).

This chapter's sample creates a small device that shows the airspeed and a speed bug, with two buttons on its [bezel](./Glossary.md#bezel). The library's matching example is [`ex22_avionics`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex22_avionics.rs), which also draws over the G1000 PFD and binds its device to a 3D object.

## Which X-Plane Version

| Part | Needs |
| --- | --- |
| `DeviceId`, `AvionicsRef::built_in` | Any X-Plane 12 |
| The pop-up and state methods of `AvionicsRef` (`set_popup_visible`, `pop_out`, `brightness_rheo`, …) | X-Plane 12.1.0 (XPLM 4.1, `xplm410`) |
| `DeviceId::Mcdu3` | X-Plane 12.4.0 (XPLM 4.3, `xplm430`) |
| `release_avionics_keyboard_focus` | X-Plane 12.4.4 (XPLM 4.4, `xplm440`) |
| Creating devices (`AvionicsDevice`), customizing X-Plane's (`CustomizedAvionics`), their [callbacks](./Glossary.md#callback), binding to objects, VR | X-Plane 12.4.4 (XPLM 4.4, `xplm440`) |
| Synthetic vision and map displays (`SvtDisplay`, `MapDisplay`) | X-Plane 12.4.4 (XPLM 4.4, `xplm440`) |

All these [features](./Glossary.md#cargo-feature) are on by default. Drawing uses Panel Graphics, which needs X-Plane 12.4.4 anyway.

## The Code

```rust,no_run
use std::cell::Cell;
use std::path::Path;
use std::rc::Rc;

use xplm_oxide::prelude::*;

/// The aircraft's indicated airspeed, in knots.
const AIRSPEED_DATAREF: &str = "sim/flightmodel/position/indicated_airspeed";

/// The device's ID (an aircraft's OBJ shows it on screens marked `ATTR_cockpit_device
/// example_speed_display`), and the name X-Plane shows for it.
const DEVICE_ID: &str = "example_speed_display";
const DEVICE_NAME: &str = "Speed Display";

/// The screen and the bezel around it, in texels. The bezel is 20 wider on each side, with
/// room for two buttons below the screen.
const SCREEN: (i32, i32) = (240, 160);
const BEZEL: (i32, i32) = (280, 240);
const SCREEN_OFFSET: (i32, i32) = (20, 60);

/// The bezel's buttons, in bezel texels: they move the speed bug down and up.
const MINUS_BUTTON: Rect = Rect::new(20, 50, 100, 10);
const PLUS_BUTTON: Rect = Rect::new(180, 50, 260, 10);
const BUG_START: i32 = 90;
const BUG_STEP: i32 = 5;

/// Text sizes and positions on the screen, in screen texels.
const SPEED_SIZE: f32 = 48.0;
const SPEED_Y: f32 = 80.0;
const BUG_SIZE: f32 = 20.0;
const BUG_Y: f32 = 30.0;
const LABEL_SIZE: f32 = 24.0;
const LABEL_RAISE: f32 = 10.0;

const SCREEN_BACKGROUND: Color = Color::from_rgba8(10, 20, 40, 255);
const BUG_COLOR: Color = Color::from_rgba8(255, 0, 255, 255);
const BUTTON: Color = Color::from_rgba8(70, 70, 80, 255);
/// The bezel's gray, as a fraction of full brightness, before X-Plane's lighting.
const BEZEL_GRAY: f32 = 0.3;

#[xplm_plugin(
    name = "Avionics Plugin in Rust",
    signature = "com.example.avionics",
    description = "A cockpit device with a screen and a bezel, shown as a pop-up.",
    new = AvionicsPlugin::new,
)]
pub struct AvionicsPlugin {
    /// The menu that shows and hides the device's pop-up.
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// X-Plane's font, made once in `plugin_start`, shared by the draw callbacks.
    font: Option<Rc<Font>>,
    /// The device. Made in `plugin_enable`, dropped in `plugin_disable`.
    device: Option<AvionicsDevice>,
}

impl AvionicsPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            font: None,
            device: None,
        }
    }

    /// Runs when the user chooses our menu item: show or hide the pop-up.
    fn on_menu(&mut self, _item: Option<MenuItemIndex>) {
        match &self.device {
            Some(device) => device.set_popup_visible(!device.is_popup_visible()),
            None => log!("avionics: the device isn't there (is the plugin enabled?)\n"),
        }
    }

    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item =
            append_item_to(plugins_menu, DEVICE_NAME).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));
        let mut menu = Menu::create_with_plugin_handler::<Self>(
            DEVICE_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        )
        .map_err(|err| err.to_string())?;
        let _item = menu
            .append_item("Show or hide the pop-up")
            .map_err(|err| err.to_string())?;
        self.menu = Some(menu);
        Ok(())
    }
}

/// Create the device. Its callbacks share the speed bug through an `Rc<Cell<_>>`.
fn create_device(font: &Rc<Font>) -> Result<AvionicsDevice, String> {
    let airspeed = DataRefFloat::find(AIRSPEED_DATAREF).map_err(|err| err.to_string())?;

    let mut options = DeviceOptions::new(DEVICE_ID, DEVICE_NAME, SCREEN);
    options.bezel_size = BEZEL;
    options.screen_offset = SCREEN_OFFSET;

    let bug = Rc::new(Cell::new(BUG_START));
    let bug_for_clicks = Rc::clone(&bug);
    let screen_font = Rc::clone(font);
    let bezel_font = Rc::clone(font);
    let mut reported = false;

    let callbacks = DeviceCallbacks::new(move |_device| {
        let result = draw_screen(&screen_font, airspeed.get(), bug.get());
        if let Err(err) = result
            && !reported
        {
            reported = true;
            log!("avionics: drawing the screen failed: {err}\n");
        }
    })
    .draw_bezel(move |_device, light| {
        if let Err(err) = draw_bezel(&bezel_font, light) {
            log!("avionics: drawing the bezel failed: {err}\n");
        }
    })
    .on_bezel_click(move |_device, x, y, status| {
        let step = if MINUS_BUTTON.contains(x, y) {
            -BUG_STEP
        } else if PLUS_BUTTON.contains(x, y) {
            BUG_STEP
        } else {
            // Not on a button: let X-Plane have the click.
            return false;
        };
        if status == MouseStatus::Down {
            bug_for_clicks.set(bug_for_clicks.get().saturating_add(step));
        }
        true
    })
    .on_bezel_cursor(|_device, x, y| {
        if MINUS_BUTTON.contains(x, y) || PLUS_BUTTON.contains(x, y) {
            CursorStatus::Button
        } else {
            CursorStatus::Default
        }
    })
    // In a 3D cockpit, follow the instrument brightness knob.
    .brightness(|_device, inputs| inputs.rheostat);

    AvionicsDevice::create(&options, callbacks).map_err(|err| err.to_string())
}

/// The screen: the airspeed, and the speed bug under it. Drawn every frame, in screen texels.
fn draw_screen(font: &Font, knots: f32, bug: i32) -> Result<(), String> {
    let (width, height) = SCREEN;
    fill(SCREEN_BACKGROUND, Rect::new(0, height, width, 0))?;
    let center = px(width) / 2.0;
    font.draw_string(
        Color::WHITE,
        SPEED_SIZE,
        center,
        SPEED_Y,
        &format!("{knots:.0} kt"),
        Justification::Center,
    )
    .map_err(|err| err.to_string())?;
    font.draw_string(
        BUG_COLOR,
        BUG_SIZE,
        center,
        BUG_Y,
        &format!("bug {bug} kt"),
        Justification::Center,
    )
    .map_err(|err| err.to_string())
}

/// The bezel: a frame, black behind the screen, and the two buttons. In bezel texels.
fn draw_bezel(font: &Font, light: BezelLight) -> Result<(), String> {
    let (width, height) = BEZEL;
    // X-Plane says how the cockpit is lit; scale the frame's gray by it.
    let frame = Color::rgba(
        BEZEL_GRAY * light.red,
        BEZEL_GRAY * light.green,
        BEZEL_GRAY * light.blue,
        1.0,
    );
    fill(frame, Rect::new(0, height, width, 0))?;

    // Black under the screen, so the screen's colors show as drawn.
    let (screen_width, screen_height) = SCREEN;
    let (left, bottom) = SCREEN_OFFSET;
    fill(
        Color::BLACK,
        Rect::new(
            left,
            bottom.saturating_add(screen_height),
            left.saturating_add(screen_width),
            bottom,
        ),
    )?;

    for (button, label) in [(MINUS_BUTTON, "-"), (PLUS_BUTTON, "+")] {
        fill(BUTTON, button)?;
        font.draw_string(
            Color::WHITE,
            LABEL_SIZE,
            f32::midpoint(px(button.left), px(button.right)),
            px(button.bottom) + LABEL_RAISE,
            label,
            Justification::Center,
        )
        .map_err(|err| err.to_string())?;
    }
    Ok(())
}

/// Fill a rectangle.
fn fill(color: Color, rect: Rect) -> Result<(), String> {
    let (left, top, right, bottom) = (px(rect.left), px(rect.top), px(rect.right), px(rect.bottom));
    polygon(
        color,
        &[
            Vertex::new(left, bottom),
            Vertex::new(right, bottom),
            Vertex::new(right, top),
            Vertex::new(left, top),
        ],
    )
    .map_err(|err| err.to_string())
}

/// A whole number of texels as an `f32`. Device sizes fit an `i16`, so the fallback never applies.
fn px(value: i32) -> f32 {
    f32::from(i16::try_from(value).unwrap_or(0))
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

impl Plugin for AvionicsPlugin {
    fn plugin_start(&mut self) {
        match load_font() {
            Ok(font) => self.font = Some(Rc::new(font)),
            Err(err) => log!("avionics: couldn't load the font: {err}\n"),
        }
        if let Err(err) = self.create_menu() {
            log!("avionics: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_enable(&mut self) {
        let Some(font) = &self.font else {
            return;
        };
        match create_device(font) {
            Ok(device) => {
                // Open its pop-up, so there's something to see straight away.
                device.set_popup_visible(true);
                self.device = Some(device);
            }
            Err(err) => log!("avionics: couldn't create the device: {err}\n"),
        }
    }

    fn plugin_disable(&mut self) {
        // Destroy the device, so a disabled plugin leaves nothing on screen.
        self.device = None;
    }

    fn plugin_stop(&mut self) {
        self.menu = None;
        if let Some((plugins_menu, parent_item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, parent_item);
        }
        self.device = None;
        self.font = None;
    }

    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

In X-Plane, a pop-up called "Speed Display" opens. It has a dark screen showing the airspeed (`0 kt` on the ground) and, in magenta, `bug 90 kt`. The screen sits inside a gray frame with **-** and **+** buttons under it. Click them and the bug moves by 5 knots. The cursor turns into a hand over them. Close the pop-up, and **Plugins → Speed Display → Show or hide the pop-up** opens it again.

## Screen and Bezel

A device has two parts, each drawn by its own callback:

- The **screen**, the display itself. The sample's is 240 by 160.
- The **bezel**, the frame around it, with its buttons and knobs. It's drawn only in the pop-up. In a 3D cockpit, the aircraft's model is the frame.

**Their coordinates are [texels](./Glossary.md#texel)** (pixels of the device's own picture), with (0, 0) at the bottom-left corner and y up. The screen's callback measures from the screen's corner, the bezel's from the bezel's. No transform is needed, unlike a [window](./11_Panel_Graphics.md#coordinates). X-Plane scales the device to fit its pop-up, so always draw at the device's own size.

**Paint the bezel black behind the screen.** The screen seems to be blended with what the bezel drew under it. When `ex22_avionics` first ran with a gray bezel, its dark blue screen showed as a gray close to the bezel's. On black, the screen's colors show as drawn.

```rust,ignore
let mut options = DeviceOptions::new(DEVICE_ID, DEVICE_NAME, SCREEN);
options.bezel_size = BEZEL;
options.screen_offset = SCREEN_OFFSET;
```

`DeviceOptions::new(id, name, screen_size)` describes the device. It has these fields:

| Field | Default | Meaning |
| --- | --- | --- |
| `id` | (given) | The device's ID, which an aircraft's OBJ names with `ATTR_cockpit_device` to show it. 1 to 64 bytes, no spaces, not used by another device. |
| `name` | (given) | The name X-Plane shows for it. |
| `screen_size` | (given) | The screen's width and height. |
| `bezel_size` | the screen's size | The bezel's width and height. At least the screen's size plus its offset. |
| `screen_offset` | `(0, 0)` | Where the screen's bottom-left corner sits in the bezel. |
| `draw_on_demand` | `false` | Draw the screen only when you ask (`needs_drawing()`), instead of every frame. |
| `window_with_chrome` | `false` | Put the pop-up's close and pop-out buttons outside the bezel, not over it. |

## Creating the Device

`AvionicsDevice::create(&options, callbacks)` returns `Result<AvionicsDevice, AvionicsError>`. The `AvionicsDevice` is the [handle](./Glossary.md#handle). Dropping it destroys the device.

The callbacks go in a `DeviceCallbacks`. `DeviceCallbacks::new(screen)` takes the screen's draw callback, which every device needs. The rest are added with methods:

| Method | Called | Returns |
| --- | --- | --- |
| `new(screen)` | Every frame (or on demand), to draw the screen. X-Plane doesn't clear it between calls, so draw all of it. | Nothing. |
| `draw_bezel(callback)` | To draw the bezel, while the pop-up is visible. Gets a `BezelLight`, the ambient light's `red`, `green` and `blue` (0 to 1), to tint the bezel with. | Nothing. |
| `brightness(callback)` | To decide the screen's brightness in the 3D cockpit. Gets `BrightnessInputs`. They're the brightness knob's setting (`rheostat`), the brightness that keeps the screen readable in the current light (`ambient`, what a screen with a light sensor would use), and the bus voltage (`bus_volts_ratio`). | 0.0 to 1.0. Without it, X-Plane decides. |
| `on_screen_click`, `on_bezel_click` | The mouse is pressed, dragged or released on the screen or bezel. | `true` if the device took the click. |
| `on_screen_right_click`, `on_bezel_right_click` | The same, for the right button. | `true` if taken. |
| `on_screen_wheel`, `on_bezel_wheel` | The mouse wheel turns. Gets a `MouseWheel`. | `true` if taken. |
| `on_screen_cursor`, `on_bezel_cursor` | X-Plane asks which cursor to show. | A `CursorStatus`. |
| `on_key` | A key is pressed while the device has the [keyboard focus](./Glossary.md#keyboard-focus), or the device loses the focus. Gets a `KeyEvent`. | `true` if taken. |
| `on_touch` | A touch zone you drew with `TouchAction::Identifier` is clicked (see [Touch Zones](./11_Panel_Graphics.md#touch-zones)). | Nothing. |

Each callback gets an `AvionicsRef` for the device first. Positions are in the screen's or the bezel's texels.

**Returning `false` from a click passes it on.** The sample's bezel callback returns `false` when the click misses its buttons, so X-Plane can use it (to drag the pop-up, say).

**No device callback gets the [plugin struct](./Glossary.md#plugin-struct).** The callbacks are separate [closures](./Glossary.md#closure), so they share state in other ways. The sample shares the speed bug between the click callback, which changes it, and the screen callback, which draws it, through an `Rc<Cell<i32>>`, as in [Panel Graphics](./11_Panel_Graphics.md#touch-zones). The font is shared the same way, as an `Rc<Font>`. To reach the plugin struct, call [`with_state`](./Glossary.md#with_state).

**A panic in a callback never reaches X-Plane.** It's caught and logged. If X-Plane calls one of a device's callbacks while another of them is still running (a [re-entrant call](./Glossary.md#re-entrant-call)), the second call is skipped.

## Enable and Disable

```rust,ignore
fn plugin_disable(&mut self) {
    // Destroy the device, so a disabled plugin leaves nothing on screen.
    self.device = None;
}
```

**Create devices in `plugin_enable` and drop them in `plugin_disable`,** not in `plugin_start` and `plugin_stop`. When the user disables a plugin, X-Plane stops calling its callbacks, but keeps its devices. A device kept while disabled stays on screen as a frozen picture that doesn't respond. The sample makes its font in `plugin_start` (it shows nothing, so it can stay) and its device in `plugin_enable`.

The menu [handler](./Glossary.md#handler) reaches the device through the plugin struct (`self.device`), so it never holds on to a device that's gone.

**Don't drop a device inside one of its own callbacks.** The device is destroyed, but its callbacks are leaked (kept in memory for good) rather than freed while they're running. Drop it from `plugin_disable`, a menu handler or a [flight loop](./Glossary.md#flight-loop) instead.

## The Pop-up and the Device's State

`AvionicsDevice` works as an `AvionicsRef` (it derefs to one), which has the pop-up and state methods. All need X-Plane 12.1.0 (XPLM 4.1, the `xplm410` feature, on by default).

| Method | Does |
| --- | --- |
| `set_popup_visible(bool)`, `is_popup_visible()` | Show or hide the pop-up. |
| `pop_out()`, `is_popped_out()` | Move the pop-up into its own window of the operating system. |
| `geometry()`, `set_geometry(rect)` | The pop-up's place in X-Plane's window, in [boxels](./Glossary.md#boxel). |
| `geometry_os()`, `set_geometry_os(rect)` | A popped-out pop-up's place, in the operating system's pixels. |
| `take_keyboard_focus()`, `has_keyboard_focus()` | Send keys to the device's `on_key`. Does nothing while the pop-up is hidden. |
| `brightness_rheo()`, `set_brightness_rheo(ratio)` | The brightness knob the device follows, 0 to 1. |
| `bus_volts_ratio()` | The electrical bus voltage, as a ratio of normal. `None` if the aircraft doesn't use the device. |
| `cursor_position()` | Where the mouse is on the screen, if it's over it. |
| `is_bound()` | Whether the current aircraft shows the device. |
| `needs_drawing()` | Ask for a redraw, for a device made with `draw_on_demand`. |

**`release_avionics_keyboard_focus()` gives the keyboard back to X-Plane** from whichever device's pop-up has it. The `release_keyboard_focus()` from [Windows](./9_Windows.md#the-keyboard) doesn't, because it covers plugin windows only. Releasing needs X-Plane 12.4.4 (XPLM 4.4), though taking the focus needs only 12.1.0. `ex22_avionics` has a menu item for it.

Some of these behave unexpectedly in X-Plane 12.4.4:

- **No SDK call brings a popped-out device back.** Hide its pop-up and show it again, and it comes back inside X-Plane's window. `set_geometry` doesn't do it.
- **`geometry()` reads all zeros while the device is popped out.** Use `geometry_os()` then.
- **`brightness_rheo()` read 0** for a built-in device the aircraft doesn't use, whatever had been set.

These are in the library's [avionics source](https://github.com/inner-marker/xplm-oxide/blob/master/src/wrappers/xplmwrap_display/avionics.rs), not yet in its list of [SDK](./Glossary.md#sdk) discrepancies.

## X-Plane's Own Devices

`AvionicsRef::built_in(DeviceId)` gives a handle to one of X-Plane's devices, without changing it. The handle is your plugin's own, and X-Plane gives the same one every time. `DeviceId` lists them. They include the GNS 430 and 530, the G1000 PFDs and MFD, the CDUs, the Primus displays and the Airbus MCDUs, pilot and copilot.

```rust,ignore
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
```

### Drawing over Them

`CustomizedAvionics::register(device_id, callbacks)` adds your drawing and input to one of X-Plane's devices:

```rust,ignore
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
```

`BuiltInCallbacks::new()` starts with no callbacks. Add any of these:

- `draw_before(callback)`, called before X-Plane draws the screen. Return `BuiltInDrawing::Draw` to let X-Plane draw as usual, or `BuiltInDrawing::Suppress` to stop it, leaving only your drawing.
- `draw_after(callback)`, called after X-Plane draws, to draw over it.
- The same input callbacks as a device of your own. Return `false` to let X-Plane have the click or key, so the device keeps working.

```rust,ignore
fn replace_pfd() -> BuiltInCallbacks {
    // Draw before X-Plane, and stop X-Plane drawing the screen at all.
    BuiltInCallbacks::new().draw_before(|_pfd| BuiltInDrawing::Suppress)
}
```

Dropping the `CustomizedAvionics` gives the device back to X-Plane. As with your own devices, register in `plugin_enable` and drop in `plugin_disable`.

**Several plugins can customize the same device,** and all their callbacks run. One plugin can customize a device only once at a time, so a second `register` for the same device fails with `AvionicsError::RegisterFailed`.

The fragment shows on the pilot's G1000 PFD, so fly an aircraft that has one, such as the Cessna 172 with the G1000.

## Showing a Device on a 3D Object

An aircraft shows a device where its OBJ file marks screen triangles with `ATTR_cockpit_device` and the device's ID. A plugin can also show its device on an object it loads itself:

```rust,ignore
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
```

- `bind_object(object)` takes the loaded object, and shows the device on the triangles marked with its ID. The device owns the object from then on. `unbind_object(index)` gives it back, and dropping the device unloads it.
- On failure, the object comes back in the error (`err.object`), with `err.error` saying why. It's `NoMatchingScreen` if the OBJ has no screen with the device's ID, or `AlreadyBound`.
- **For clicks on the object to reach the device,** the OBJ also needs an `ATTR_manip_device` manipulator over the screen. The cursor over it comes from `on_screen_cursor`, and the one the OBJ names isn't shown.
- To see the object, draw it with an [instance](./23_3D_Objects.md#instances).

`ex22_avionics` does all of this, with its own [`screen.obj`](https://github.com/inner-marker/xplm-oxide/tree/master/examples/ex22_avionics_assets), which shows how to write the two attributes.

## VR

**VR support for devices hasn't been tried with a headset.** `set_mapped_to_vr(true)` moves a device's pop-up into a floating window in VR, and `set_mapped_to_vr(false)` brings it back. `is_mapped_to_vr()` reads it. Mapping it to VR un-pops it, and popping it out unmaps it. These are methods of `AvionicsDevice`, so they work only for devices you create. Unless VR is running, the call does nothing and X-Plane logs a warning.

## Synthetic Vision and Maps

X-Plane can draw two complex displays for you, onto a device's screen:

- **`SvtDisplay`** draws synthetic vision, a 3D view of the terrain ahead, as on a G1000 PFD.
- **`MapDisplay`** draws a moving map of terrain, water, weather and airports, for a navigation display.

Make them **outside draw callbacks** (in `plugin_enable`, say), and keep them while you draw:

```rust,ignore
fn make_displays() -> Result<(SvtDisplay, MapDisplay), PanelGraphicsError> {
    // Outside draw callbacks. The G1000 PFD uses 14 pixels per degree.
    let svt = SvtDisplay::new(SvtSide::Pilot, 14.0)?;
    let map = MapDisplay::new(SvtSide::Pilot)?;
    Ok((svt, map))
}
```

Then draw them from the device's screen callback:

```rust,ignore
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
```

- `SvtDisplay::new(side, pixels_per_degree)` follows the pilot's or copilot's instruments (`SvtSide`). `pixels_per_degree` is the scale. With the same scale, a larger rectangle shows more of the world, not a closer view.
- `svt.draw_in(features, rect, overrides)` draws the `SvtFeatures` you choose (terrain, runways, obstacles, traffic, the flight path and more, or `ALL_LAYERS`). `overrides` (an `SvtOverrides`) replaces values X-Plane would take from the aircraft (pitch, roll, heading and more) for this draw. Pass `None` to use the aircraft's own.
- `map.draw_in(&view, overrides)` draws the `MapDisplayLayers` in `view.rect`. Weather radar and terrain warnings (EGPWS) can't be drawn together. Only one of `NEXRAD` (radar), `CLOUDS` (grayscale cloud tops) and `COLOR_IR` (false-color infrared cloud tops) can be shown at a time. Airport layouts show only when zoomed in close. `MapOverrides` sets the center, range and orientation. Without it, the map follows the aircraft and its range knob.
- `map.project(&view, overrides, latitude, longitude)` says where a place is on the map, to draw a symbol there. `unproject` does the reverse, for clicks.
- **Both draw nothing until X-Plane has loaded their terrain,** which takes a moment after they're made. Each keeps its own terrain, so make one per view.
- Neither needs a transform. Each sets up its own projection inside `rect`.

**The map's colors come from the user's aircraft.** The topography, EGPWS and NEXRAD layers take their colors from PNG "color stripes" in the aircraft's `cockpit/EFIS/` folder: `g1000_land.png`, `EGPWS.png` and `NEXRAD.png` (which must have alpha). Without them, X-Plane uses its own, in `Resources/bitmaps/world/maps/`. X-Plane reads the stripes once, when `MapDisplay::new` runs. To pick up another aircraft's colors after an aircraft change, drop the map display and create a new one.

No library example uses these displays, and the fragments haven't been run in X-Plane. What the `CLOUDS` and `COLOR_IR` layers look like hasn't been checked.

## What Hasn't Been Tried

`ex22_avionics` has been run in X-Plane 12.4.4 on macOS (everything but VR). This chapter's sample and fragments have been compiled, not run. Avionics haven't been tried on Windows or Linux. Browser (web page) content for devices isn't wrapped.
