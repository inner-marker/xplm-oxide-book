// Chapter 15, Shared Data: the watcher. Like the change callback of `ex14_shared_data`.
use xplm_oxide::prelude::*;

/// The same name, and the same type, as the writer's.
const COUNTER: &str = "example/shared/counter";

#[xplm_plugin(
    name = "Counter Watcher in Rust",
    signature = "com.example.counter-watcher",
    description = "Shares a counter with other plugins, and logs every change to it.",
    new = WatcherPlugin::new,
)]
pub struct WatcherPlugin {
    /// This plugin's share of the counter. Dropping it unshares, and stops the callback.
    shared: Option<SharedData>,
    counter: Option<DataRefInt>,
}

impl WatcherPlugin {
    fn new() -> Self {
        Self {
            shared: None,
            counter: None,
        }
    }

    /// The change callback: X-Plane calls it each time any plugin writes the counter.
    fn on_change(&mut self) {
        match &self.counter {
            Some(counter) => log!("watcher: the counter is now {}\n", counter.get()),
            None => log!("watcher: the counter changed\n"),
        }
    }

    /// Share the counter with a change callback, then find it as an int dataref.
    fn share_counter(&mut self) -> Result<(), String> {
        let shared = SharedData::share_plugin_fn::<Self>(COUNTER, DataRefType::Int, Self::on_change)
            .map_err(|err| err.to_string())?;
        let counter = DataRefInt::find(shared.name()).map_err(|err| err.to_string())?;
        log!("watcher: watching {COUNTER}, now {}\n", counter.get());
        self.shared = Some(shared);
        self.counter = Some(counter);
        Ok(())
    }
}

impl Plugin for WatcherPlugin {
    fn plugin_start(&mut self) {
        if let Err(err) = self.share_counter() {
            log!("watcher: couldn't share {COUNTER}: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.counter = None;
        self.shared = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
