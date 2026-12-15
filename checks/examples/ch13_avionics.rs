// Chapter 13, Avionics Devices. Like the device part of `ex22_avionics` in xplm-oxide.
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
/// The bezel's grey, as a fraction of full brightness, before X-Plane's lighting.
const BEZEL_GREY: f32 = 0.3;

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
    // X-Plane says how the cockpit is lit; scale the frame's grey by it.
    let frame = Color::rgba(
        BEZEL_GREY * light.red,
        BEZEL_GREY * light.green,
        BEZEL_GREY * light.blue,
        1.0,
    );
    fill(frame, Rect::new(0, height, width, 0))?;

    // Black under the screen, so the screen's colours show as drawn.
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
