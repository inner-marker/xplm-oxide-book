// Chapter 10, Dear ImGui: the fragments, checked in context. Needs the `imgui` feature.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 10 fragments",
    signature = "com.example.ch10-fragments",
    description = "The chapter's fragments, compiled.",
    new = MyPlugin::new,
)]
pub struct MyPlugin {
    clicks: u32,
    window: Option<ImguiWindow>,
}

impl MyPlugin {
    fn new() -> Self {
        Self {
            clicks: 0,
            window: None,
        }
    }

    fn options() -> WindowOptions {
        WindowOptions::new("Fragments", Rect::new(100, 500, 400, 300))
    }

    fn defaults() -> Result<ImguiWindow, ImguiError> {
        ImguiWindow::create(&Self::options(), |ui| {
            ui.text("Hello from Dear ImGui");
        })
    }

    fn configured() -> ImguiConfig {
        ImguiConfig::new()
            .xplane_font(16.0)
            // Take the keyboard only while a text field is being edited.
            .keyboard_focus(KeyboardFocus::WhileTyping)
            // No blue outline while the window has the keyboard.
            .focus_outline(None)
            .setup(|context| {
                // Let Tab, the arrows, Space and Enter reach every widget.
                let io = context.io_mut();
                io.set_config_flags(io.config_flags() | dear_imgui::ConfigFlags::NAV_ENABLE_KEYBOARD);
            })
    }

    fn own_windows() -> Result<ImguiWindow, ImguiError> {
        let config = ImguiConfig::new().fill_window(false);
        ImguiWindow::create_with(&Self::options(), config, |ui| {
            let _shown = ui
                .window("Tools")
                .size([200.0, 120.0], dear_imgui::Condition::FirstUseEver)
                .build(|| {
                    ui.text("A Dear ImGui window inside the X-Plane window");
                });
        })
    }

    fn with_plugin_struct() -> Result<ImguiWindow, ImguiError> {
        ImguiWindow::create(&Self::options(), |ui| {
            if ui.button("Count") {
                let counted = MyPlugin::with_state(|plugin| {
                    plugin.clicks = plugin.clicks.saturating_add(1);
                    plugin.clicks
                });
                match counted {
                    Ok(clicks) => log!("imgui: {clicks} clicks\n"),
                    Err(err) => log!("imgui: click not counted: {err}\n"),
                }
            }
        })
    }

    fn check_frames(&self) {
        if let Some(window) = &self.window
            && let Some(err) = window.frame_error()
        {
            log!("imgui: the window's frames fail: {err}\n");
        }
    }
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        let _config = Self::configured();
        for window in [Self::defaults(), Self::own_windows(), Self::with_plugin_struct()] {
            match window {
                Ok(window) => self.window = Some(window),
                Err(err) => log!("imgui: couldn't create the window: {err}\n"),
            }
        }
        self.check_frames();
    }

    fn plugin_stop(&mut self) {
        self.window = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
