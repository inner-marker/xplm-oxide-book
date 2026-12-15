// Chapter 16, Other Plugins. Lists the installed plugins, and sends a message to itself.
use std::cell::Cell;
use std::rc::Rc;

use xplm_oxide::prelude::*;

/// Our own message number. Numbers up to `0x00FF_FFFF` are X-Plane's, so ours go above.
const HELLO_MESSAGE: u32 = 0x0100_0001;
const MENU_NAME: &str = "Other Plugins";

#[xplm_plugin(
    name = "Other Plugins in Rust",
    signature = "com.example.other-plugins",
    description = "Lists the installed plugins, and sends a message to itself.",
    new = OtherPlugins::new,
)]
pub struct OtherPlugins {
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// How many of our own messages have arrived.
    hellos: u32,
}

impl OtherPlugins {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            hellos: 0,
        }
    }

    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, MENU_NAME).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));

        // The items' indexes, filled in once they're added, for the handler to compare against.
        let items: Rc<Cell<Option<(MenuItemIndex, MenuItemIndex)>>> = Rc::new(Cell::new(None));
        let for_handler = Rc::clone(&items);

        // A closure handler, not a method on the plugin struct: it doesn't hold the plugin
        // struct while it runs, so our own message can reach `plugin_receive_message`.
        let mut menu = Menu::create_with_handler(
            MENU_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            move |item| {
                let Some((list, send)) = for_handler.get() else {
                    return;
                };
                if item == Some(list) {
                    list_plugins();
                } else if item == Some(send) {
                    send_to_myself();
                }
            },
        )
        .map_err(|err| err.to_string())?;
        let list = menu
            .append_item("List plugins")
            .map_err(|err| err.to_string())?;
        let send = menu
            .append_item("Send a message to myself")
            .map_err(|err| err.to_string())?;
        items.set(Some((list, send)));
        self.menu = Some(menu);
        Ok(())
    }
}

/// Log every loaded plugin: its ID, name, signature, whether it's enabled, and its file.
fn list_plugins() {
    let count = count_plugins();
    log!("other: {count} plugins loaded\n");
    for index in 0..count {
        let id = get_plugin_by_index(index);
        match get_plugin_info(id) {
            Ok(info) => log!(
                "other: {id}: {} ({}), {}, {}\n",
                info.name,
                info.signature,
                if is_plugin_enabled(id) { "enabled" } else { "disabled" },
                info.path,
            ),
            Err(err) => log!("other: {id}: no info: {err:?}\n"),
        }
    }
}

/// Find this plugin by its signature, and send it our message, with no data.
fn send_to_myself() {
    let me = find_plugin_by_signature("com.example.other-plugins");
    if me == XPLM_NO_PLUGIN_ID {
        log!("other: couldn't find myself\n");
        return;
    }
    log!("other: sending to plugin {me}\n");
    send_plugin_message::<()>(me, HELLO_MESSAGE, None);
    // Delivery is synchronous: `plugin_receive_message` has already run.
    log!("other: sent\n");
}

impl Plugin for OtherPlugins {
    fn plugin_start(&mut self) {
        if let Err(err) = self.create_menu() {
            log!("other: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}

    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        // X-Plane's own messages arrive here too; only ours is handled.
        if msg.message == HELLO_MESSAGE {
            self.hellos = self.hellos.saturating_add(1);
            log!(
                "other: hello number {} from plugin {}\n",
                self.hellos,
                msg.from
            );
        }
    }
}
