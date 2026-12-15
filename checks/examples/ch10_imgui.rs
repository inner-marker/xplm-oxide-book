// Chapter 10, Dear ImGui. Like `ex11_imgui` in xplm-oxide. Needs the `imgui` feature.
use xplm_oxide::prelude::*;

/// The aircraft's indicated airspeed, in knots.
const AIRSPEED_DATAREF: &str = "sim/flightmodel/position/indicated_airspeed";

/// The window's title, and the name of our item in the Plugins menu.
const TITLE: &str = "Flight Notes";

/// The window's size, and its distance from the top-left corner of the screen, in boxels.
const WIDTH: i32 = 320;
const HEIGHT: i32 = 180;
const MARGIN: i32 = 100;

/// The text size, in pixels.
const FONT_SIZE: f32 = 16.0;

#[xplm_plugin(
    name = "Dear ImGui Plugin in Rust",
    signature = "com.example.imgui",
    description = "A Dear ImGui window: a live airspeed, a text field and a button.",
    new = ImguiPlugin::new,
)]
pub struct ImguiPlugin {
    /// Our submenu. Declared (and so dropped) before the window: its handler uses the window.
    menu: Option<Menu>,
    /// The item we added to X-Plane's Plugins menu, which the submenu hangs from.
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// The window. Dropping it destroys it.
    window: Option<ImguiWindow>,
}

impl ImguiPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            window: None,
        }
    }

    /// Create the window. Its UI closure owns everything the UI uses.
    fn create_window() -> Result<ImguiWindow, String> {
        let airspeed = DataRefFloat::find(AIRSPEED_DATAREF).map_err(|err| err.to_string())?;

        let screen = get_screen_bounds_global();
        let left = screen.left.saturating_add(MARGIN);
        let top = screen.top.saturating_sub(MARGIN);
        let options = WindowOptions::new(
            TITLE,
            Rect::new(left, top, left.saturating_add(WIDTH), top.saturating_sub(HEIGHT)),
        );
        // X-Plane's own font: easier to read than Dear ImGui's built-in one.
        let config = ImguiConfig::new().xplane_font(FONT_SIZE);

        // State that lasts from one frame to the next.
        let mut note = String::new();
        let mut saved: u32 = 0;

        ImguiWindow::create_with(&options, config, move |ui| {
            ui.text(format!("Airspeed: {:.0} kt", airspeed.get()));
            ui.separator();

            ui.text("Note");
            ui.same_line();
            // "##note" is a hidden label: Dear ImGui needs one, but shows nothing after "##".
            let _changed = ui.input_text("##note", &mut note).hint("Type here").build();
            focus_ring(ui);

            if ui.button("Save to the log") {
                saved = saved.saturating_add(1);
                log!("imgui: note {saved}: {note}\n");
                note.clear();
            }
            ui.same_line();
            ui.text(format!("{saved} saved"));
        })
        .map_err(|err| err.to_string())
    }

    /// A submenu under Plugins whose only item shows `window` again after the user closes it.
    fn create_menu(&mut self, window: WindowRef) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, TITLE).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));

        // The handler only needs the window, so it keeps a copy of its `WindowRef`.
        let mut menu = Menu::create_with_handler(
            TITLE,
            Some(plugins_menu),
            parent_item.as_raw(),
            move |_item| {
                window.set_visible(true);
                window.bring_to_front();
            },
        )
        .map_err(|err| err.to_string())?;
        let _item = menu.append_item("Show window").map_err(|err| err.to_string())?;
        self.menu = Some(menu);
        Ok(())
    }
}

impl Plugin for ImguiPlugin {
    fn plugin_start(&mut self) {
        match Self::create_window() {
            Ok(window) => {
                if let Err(err) = self.create_menu(*window) {
                    log!("imgui: couldn't create the menu: {err}\n");
                }
                self.window = Some(window);
            }
            Err(err) => log!("imgui: couldn't create the window: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        // The menu first: its handler uses the window.
        self.menu = None;
        if let Some((plugins_menu, parent_item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, parent_item);
        }
        self.window = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
