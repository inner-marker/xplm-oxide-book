// Chapter 8, Menus: the fragments marked `ignore` in the chapter, checked here.
// Not shown in the book as a whole program.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Menus Fragments",
    signature = "com.example.menus_fragments",
    description = "Compile check for chapter 8's fragments."
)]
#[derive(Default)]
pub struct FragmentsPlugin {
    menu: Option<Menu>,
    item: Option<MenuItemIndex>,
}

impl FragmentsPlugin {
    fn more(&mut self) {
        if let Some(menu) = &mut self.menu
            && let Some(item) = self.item
        {
            // Grey an item out, and back.
            menu.enable_item(item, false);
            menu.enable_item(item, true);
            // Rename it.
            if let Err(err) = menu.set_item_name(item, "Say goodbye") {
                log!("menus: couldn't rename the item: {err}\n");
            }
            // Read the check mark.
            if menu.check_item_state(item) == MenuItemChecked::Checked {
                log!("menus: checked\n");
            }
            // Remove it. Later items move up one.
            if let Err(err) = menu.remove_item(item) {
                log!("menus: couldn't remove the item: {err}\n");
            }
            self.item = None;
        }
    }

    fn closure_menu(&mut self) {
        // Only a plugin loaded with the user's aircraft gets the aircraft menu.
        let Some(aircraft_menu) = get_aircraft_menu_id() else {
            return;
        };
        let parent_item = match append_item_to(aircraft_menu, "My aircraft") {
            Ok(index) => index,
            Err(err) => {
                log!("menus: couldn't add to the aircraft menu: {err}\n");
                return;
            }
        };
        match Menu::create_with_handler("My aircraft", Some(aircraft_menu), parent_item.as_raw(), |item| {
            log!("menus: chose {item:?}\n");
        }) {
            Ok(menu) => self.menu = Some(menu),
            Err(err) => log!("menus: couldn't create the menu: {err}\n"),
        }
    }
}

impl Plugin for FragmentsPlugin {
    fn plugin_start(&mut self) {
        self.closure_menu();
        self.more();
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
