// Chapter 8, Menus. Like `ex7_menus` in xplm-oxide.
use xplm_oxide::prelude::*;

/// The name of our item in X-Plane's Plugins menu, and of the submenu under it.
const MENU_NAME: &str = "Menus Example";

/// X-Plane's command that pauses and unpauses the simulator.
const PAUSE_COMMAND: &str = "sim/operation/pause_toggle";

#[xplm_plugin(
    name = "Menus Plugin in Rust",
    signature = "com.example.menus",
    description = "A submenu under Plugins: an action, a check mark, a command and a reload.",
    new = MenusPlugin::new,
)]
pub struct MenusPlugin {
    /// Our submenu. Dropping it destroys it.
    menu: Option<Menu>,
    /// The item we added to X-Plane's Plugins menu, which the submenu hangs from.
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// The submenu's items, as `append_item` numbered them.
    hello_item: Option<MenuItemIndex>,
    verbose_item: Option<MenuItemIndex>,
    reload_item: Option<MenuItemIndex>,
    /// What the check-mark item controls.
    verbose: bool,
}

impl MenusPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            hello_item: None,
            verbose_item: None,
            reload_item: None,
            verbose: false,
        }
    }

    /// Runs when the user chooses one of our items (but not the command item).
    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        if item.is_some() && item == self.hello_item {
            log!("menus: hello\n");
            if self.verbose {
                log!("menus: (verbose) the hello item is {item:?}\n");
            }
        } else if item.is_some() && item == self.verbose_item {
            self.verbose = !self.verbose;
            self.show_verbose_check();
        } else if item.is_some() && item == self.reload_item {
            // X-Plane reloads the plugin after this handler returns.
            reload_this_plugin(false);
        }
    }

    /// Make the check mark match `self.verbose`.
    fn show_verbose_check(&self) {
        if let (Some(menu), Some(item)) = (&self.menu, self.verbose_item) {
            let check = if self.verbose {
                MenuItemChecked::Checked
            } else {
                MenuItemChecked::Unchecked
            };
            menu.check_item(item, check);
        }
    }

    /// Build the submenu. Returns early, with a log line, if a step fails.
    fn create_menu(&mut self) {
        let Some(plugins_menu) = get_plugin_menu_id() else {
            log!("menus: no Plugins menu\n");
            return;
        };
        // The item in the Plugins menu that our submenu hangs from.
        let parent_item = match append_item_to(plugins_menu, MENU_NAME) {
            Ok(index) => index,
            Err(err) => {
                log!("menus: couldn't add to the Plugins menu: {err}\n");
                return;
            }
        };
        self.plugins_menu_item = Some((plugins_menu, parent_item));

        let mut menu = match Menu::create_with_plugin_handler::<Self>(
            MENU_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        ) {
            Ok(menu) => menu,
            Err(err) => {
                log!("menus: couldn't create the menu: {err}\n");
                return;
            }
        };

        self.hello_item = Self::logged(menu.append_item("Say hello"));
        self.verbose_item = Self::logged(menu.append_item("Verbose logging"));
        menu.append_separator();
        match Command::find(PAUSE_COMMAND) {
            Ok(pause) => {
                if let Err(err) = menu.append_item_with_command("Pause", &pause) {
                    log!("menus: couldn't add the pause item: {err}\n");
                }
            }
            Err(err) => log!("menus: couldn't find {PAUSE_COMMAND}: {err}\n"),
        }
        self.reload_item = Self::logged(menu.append_item("Reload this plugin"));

        self.menu = Some(menu);
        self.show_verbose_check();
    }

    /// Keep an item's index, or log why it couldn't be added.
    fn logged(result: Result<MenuItemIndex, MenuItemError>) -> Option<MenuItemIndex> {
        match result {
            Ok(index) => Some(index),
            Err(err) => {
                log!("menus: couldn't add an item: {err}\n");
                None
            }
        }
    }
}

impl Plugin for MenusPlugin {
    fn plugin_start(&mut self) {
        self.create_menu();
    }

    fn plugin_stop(&mut self) {
        // Destroy the submenu, then remove the item it hung from: destroying a submenu doesn't.
        self.menu = None;
        if let Some((plugins_menu, parent_item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, parent_item);
        }
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
