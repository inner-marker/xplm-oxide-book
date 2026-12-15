// Chapter 15, Shared Data: the writer. Like the menu half of `ex14_shared_data` in xplm-oxide.
use xplm_oxide::prelude::*;

/// The shared counter's name. Every plugin that shares this name as an int sees the same value.
const COUNTER: &str = "example/shared/counter";
const MENU_NAME: &str = "Counter Writer";

#[xplm_plugin(
    name = "Counter Writer in Rust",
    signature = "com.example.counter-writer",
    description = "Shares a counter with other plugins, and adds 1 to it from a menu.",
    new = WriterPlugin::new,
)]
pub struct WriterPlugin {
    /// This plugin's share of the counter. Dropping it unshares.
    shared: Option<SharedData>,
    /// The counter, read and written like any other int dataref.
    counter: Option<DataRefInt>,
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
}

impl WriterPlugin {
    fn new() -> Self {
        Self {
            shared: None,
            counter: None,
            menu: None,
            plugins_menu_item: None,
        }
    }

    /// Share the counter (without a change callback), then find it as an int dataref.
    fn share_counter(&mut self) -> Result<(), String> {
        let shared = SharedData::share(COUNTER, DataRefType::Int).map_err(|err| err.to_string())?;
        // Sharing created the data if no other plugin had, so `find` works now.
        let counter = DataRefInt::find(shared.name()).map_err(|err| err.to_string())?;
        self.shared = Some(shared);
        self.counter = Some(counter);
        Ok(())
    }

    /// Runs when the user chooses our menu item: add 1 to the counter.
    fn on_menu(&mut self, _item: Option<MenuItemIndex>) {
        let Some(counter) = &self.counter else {
            log!("writer: no counter to change\n");
            return;
        };
        let new_value = counter.get().wrapping_add(1);
        // Every plugin sharing the counter with a callback is told, before `set` returns.
        match counter.set(new_value) {
            Ok(()) => log!("writer: set the counter to {new_value}\n"),
            Err(err) => log!("writer: couldn't set the counter: {err}\n"),
        }
    }

    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, MENU_NAME).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));
        let mut menu = Menu::create_with_plugin_handler::<Self>(
            MENU_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        )
        .map_err(|err| err.to_string())?;
        let _item = menu
            .append_item("Increment the shared counter")
            .map_err(|err| err.to_string())?;
        self.menu = Some(menu);
        Ok(())
    }
}

impl Plugin for WriterPlugin {
    fn plugin_start(&mut self) {
        if let Err(err) = self.share_counter() {
            log!("writer: couldn't share {COUNTER}: {err}\n");
        }
        if let Err(err) = self.create_menu() {
            log!("writer: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
        self.counter = None;
        // Unshare. The counter stays in X-Plane, with its value, for the other plugins.
        self.shared = None;
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
