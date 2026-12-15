// Chapter 16, Other Plugins: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

/// A message the two plugins agreed on: "add your count to this i32".
const ADD_YOUR_COUNT: u32 = 0x0100_0002;
/// A message every plugin of ours listens for.
const SETTINGS_CHANGED: u32 = 0x0100_0003;

#[xplm_plugin(
    name = "Chapter 16 fragments",
    signature = "com.example.ch16-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    count: i32,
}

fn ask_for_count() {
    let counter = find_plugin_by_signature("com.example.counter");
    if counter == XPLM_NO_PLUGIN_ID {
        log!("other: the counter plugin isn't installed\n");
        return;
    }
    // Lend `total` for the call. The receiver has run when `send_plugin_message` returns.
    let mut total: i32 = 0;
    send_plugin_message(counter, ADD_YOUR_COUNT, Some(&mut total));
    log!("other: the counter says {total}\n");
}

fn broadcast() {
    // To every enabled plugin that has a message handler.
    send_plugin_message::<()>(XPLM_NO_PLUGIN_ID, SETTINGS_CHANGED, None);
}

fn by_path_and_info() {
    let me = get_plugin_id();
    if let Ok(info) = get_plugin_info(me) {
        let same = find_plugin_by_path(&info.path);
        log!("other: found myself by path: {}\n", same == me);
    }
}

fn enable_and_disable(other: XPLMPluginID) {
    if is_plugin_enabled(other) {
        disable_plugin(other);
    } else if let Err(err) = enable_plugin(other) {
        log!("other: plugin {other} wouldn't enable: {err:?}\n");
    }
}

fn features() {
    let feature = XPLMFeature::WantsDatarefNotifications;
    if feature.is_supported() {
        match feature.set_enabled(true) {
            Ok(()) => log!("other: {} is on\n", feature.as_str()),
            Err(err) => log!("other: {err}\n"),
        }
    }
    match enumerate_features() {
        Ok(all) => log!("other: X-Plane's features: {all:?}\n"),
        Err(err) => log!("other: couldn't list the features: {err:?}\n"),
    }
}

fn reload_everything() {
    // X-Plane first shows a dialog; all plugins reload when the user dismisses it.
    reload_all_plugins();
}

impl MyPlugin {
    fn receive(&mut self, msg: &PluginMessage) {
        if msg.message != ADD_YOUR_COUNT {
            return;
        }
        let Some(param) = msg.data else {
            log!("other: ADD_YOUR_COUNT arrived without its i32\n");
            return;
        };
        // SAFETY: the plugins that send ADD_YOUR_COUNT agreed to lend an `i32`, and
        // `send_plugin_message` keeps it alive until every receiver has returned. We use it
        // only here, and don't keep the pointer.
        let total = unsafe { &mut *param.cast::<i32>() };
        *total = total.saturating_add(self.count);
    }
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}

    fn plugin_enable(&mut self) {
        ask_for_count();
        broadcast();
        by_path_and_info();
        enable_and_disable(XPLM_NO_PLUGIN_ID);
        features();
        if self.count < 0 {
            reload_everything();
        }
    }

    fn plugin_disable(&mut self) {}

    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        self.receive(&msg);
    }
}
