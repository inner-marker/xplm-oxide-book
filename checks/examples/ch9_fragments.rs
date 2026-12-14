// Chapter 9, Windows: the fragments marked `ignore` in the chapter, checked here.
// Not shown in the book as a whole program.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Windows Fragments",
    signature = "com.example.windows_fragments",
    description = "Compile check for chapter 9's fragments."
)]
#[derive(Default)]
pub struct MyPlugin {
    clicks: u32,
    sniffer: Option<KeySniffer>,
    window: Option<Window>,
}

fn callbacks() -> WindowCallbacks {
    WindowCallbacks::new(|_window| {})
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
        .on_key(|_window, key| {
            if key.flags.contains(KeyFlags::DOWN) {
                log!("windows: key {:?}\n", key.virtual_key);
            }
        })
}

fn window_methods(window: WindowRef) {
    // Pop the window out into its own OS window, and back.
    window.set_positioning_mode(WindowPositioningMode::PopOut, None);
    window.set_positioning_mode(WindowPositioningMode::Free, None);

    // Keep it in the top-right corner when X-Plane's window is resized.
    if let Err(err) = window.set_gravity(WindowGravity::TOP_RIGHT) {
        log!("windows: {err}\n");
    }
    // Let the user resize it, between these sizes in boxels.
    if let Err(err) = window.set_resizing_limits((150, 50), (600, 300)) {
        log!("windows: {err}\n");
    }

    // Take the keyboard, so key presses go to `on_key`.
    window.take_keyboard_focus();
}

fn screen() {
    for monitor in monitors_global() {
        log!("windows: monitor {} is {:?}\n", monitor.index, monitor.bounds);
    }
    if get_modifier_keys().contains(KeyFlags::SHIFT) {
        log!("windows: Shift is down\n");
    }
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        match KeySniffer::register(SniffOrder::AfterWindows, |key| {
            if key.flags.contains(KeyFlags::DOWN) {
                log!("windows: X-Plane got key {:?}\n", key.virtual_key);
            }
            SniffResult::PassOn
        }) {
            Ok(sniffer) => self.sniffer = Some(sniffer),
            Err(err) => log!("windows: couldn't register the key sniffer: {err}\n"),
        }
        let options = WindowOptions::new("Fragments", Rect::new(100, 400, 300, 300));
        match Window::create(&options, callbacks()) {
            Ok(window) => {
                window_methods(*window);
                self.window = Some(window);
            }
            Err(err) => log!("windows: {err}\n"),
        }
        screen();
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
