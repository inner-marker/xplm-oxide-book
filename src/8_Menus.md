# Menus

Most plugins put their controls in X-Plane's **Plugins** menu, in a submenu with the plugin's name. This chapter builds one, with an item that does something, an item with a check mark, an item that runs a command, and an item that reloads the plugin.

It uses the [plugin struct](./Glossary.md#plugin-struct) and [callbacks](./Glossary.md#callback) from the [Flight Loops](./3_Flight_Loops.md) chapter, and commands from the [Commands](./5_Commands.md) chapter. The library's matching example is [`ex7_menus`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex7_menus.rs).

## The Code

```rust,no_run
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
```

In X-Plane, **Plugins → Menus Example** opens the submenu:

- **Say hello** logs `menus: hello`.
- **Verbose logging** turns a check mark on and off, and with it the extra log line.
- **Pause** pauses and unpauses the simulator, by running X-Plane's command.
- **Reload this plugin** unloads the plugin and loads it again. The submenu disappears and comes back, and the check mark is off again, because the plugin struct is built anew.

## How a Menu Is Put Together

X-Plane's menus are a tree:

1. **The Plugins menu** belongs to X-Plane. `get_plugin_menu_id()` returns its ID, a `MenuID`.
2. **An item in the Plugins menu**, added with `append_item_to`, is where your submenu hangs. Its name is what the user sees in the Plugins menu.
3. **Your submenu**, a `Menu`, is attached to that item. It's the [handle](./Glossary.md#handle) you own. Dropping it destroys the submenu.
4. **The submenu's items**, added with `append_item`, are what the user chooses.

```rust,ignore
let parent_item = match append_item_to(plugins_menu, MENU_NAME) {
    // ...
};
let mut menu = match Menu::create_with_plugin_handler::<Self>(
    MENU_NAME,
    Some(plugins_menu),
    parent_item.as_raw(),
    Self::on_menu,
) {
    // ...
};
```

`Menu::create_with_plugin_handler` takes:

1. **The menu's name.** X-Plane shows it only for a menu in the menu bar, but it must not be empty.
2. **The parent menu**, here the Plugins menu. `None` puts the menu in X-Plane's menu bar instead.
3. **The index of the parent item** it hangs from, as a plain `i32` (`parent_item.as_raw()`).
4. **The handler**, a method of the plugin struct.

**Indexes in the Plugins menu are your plugin's own.** X-Plane numbers the items a plugin adds to the Plugins menu from 0, counting only that plugin's items. So your parent item's index doesn't change when other plugins add or remove theirs.

## Items and the Handler

```rust,ignore
self.hello_item = Self::logged(menu.append_item("Say hello"));
```

`append_item` adds an item and returns its index, a `MenuItemIndex`. Keep the index. It's how the [handler](./Glossary.md#handler) knows which item was chosen. The sample keeps each one in a field of the plugin struct.

```rust,ignore
fn on_menu(&mut self, item: Option<MenuItemIndex>) {
    if item.is_some() && item == self.hello_item {
        // ...
    }
}
```

When the user chooses an item, X-Plane calls the handler with that item's index. It's an `Option`. `None` means `xplm-oxide` has no index for the item, and the handler should ignore it. Compare it with the indexes you kept. The `item.is_some()` check stops `None` from matching a field that's also `None` because adding that item failed.

Like the other `*_plugin_handler` helpers, `create_with_plugin_handler` reaches the plugin struct with [`with_state`](./Glossary.md#with_state). If the struct is busy (a [re-entrant call](./Glossary.md#re-entrant-call)), the click is logged and ignored.

There are two other ways to create a menu:

| Function | The handler | Use it when |
| --- | --- | --- |
| `Menu::create(name, parent, parent_item)` | None. | The menu holds only submenus, or only command items. |
| `Menu::create_with_handler(name, parent, parent_item, closure)` | A [closure](./Glossary.md#closure), `FnMut(Option<MenuItemIndex>)`. | The handler keeps its own state. |
| `Menu::create_with_plugin_handler::<T>(name, parent, parent_item, method)` | A method of the plugin struct, `fn(&mut T, Option<MenuItemIndex>)`. | The handler uses the plugin struct's fields. |

## Check Marks

```rust,ignore
menu.check_item(item, check);
```

`check_item` sets an item's check mark to one of:

- `MenuItemChecked::Checked` shows a check mark.
- `MenuItemChecked::Unchecked` is an item that can be checked, but isn't. X-Plane shows a grayed-out check mark.
- `MenuItemChecked::NoCheck` is an ordinary item, with no check mark (the default).

X-Plane doesn't toggle the check mark when the item is chosen. Your handler does. Keep the setting it shows in the plugin struct (here `verbose`), and set the check mark from it, so the two can't disagree. `check_item_state(item)` reads the check mark back.

## Separators

```rust,ignore
menu.append_separator();
```

`append_separator` adds a line between items.

**A separator takes an index, like an item.** Here "Say hello" is 0, "Verbose logging" is 1, the separator is 2, "Pause" is 3 and "Reload this plugin" is 4. The [SDK](./Glossary.md#sdk)'s header doesn't say so ([SDK discrepancy 11](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#11-menu-separators-take-an-item-index)). `xplm-oxide` keeps track of it for you. The index `append_item` returns is always the one the handler gets.

## Items That Run a Command

```rust,ignore
if let Err(err) = menu.append_item_with_command("Pause", &pause) {
    // ...
}
```

`append_item_with_command` adds an item that runs a [command](./5_Commands.md) when it's chosen. Your handler isn't called for it. This is often the better way to give a menu item an action:

- X-Plane shows the command's keyboard shortcut next to the item, if the user has assigned one.
- The same action is available from a key, a joystick button or a cockpit switch, through the command.

For an action of your own, [create a command](./5_Commands.md#creating-a-command) with a handler, and add a menu item for it.

## Reloading the Plugin

```rust,ignore
reload_this_plugin(false);
```

`reload_this_plugin` unloads the plugin, then loads it again and starts it as if X-Plane were starting up. X-Plane calls `plugin_disable` and `plugin_stop`, then `plugin_start` and `plugin_enable`. Other plugins aren't affected. It happens after the handler returns.

With `true`, X-Plane shows a dialog once the plugin is unloaded, so you can copy a new build of the `.xpl` into place before it's loaded again. This makes it a quick way to try a change without restarting X-Plane.

It needs X-Plane 12.4.4 (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default).

## Changing Items Later

`Menu` has methods to change items after they're added:

| Method | Does |
| --- | --- |
| `set_item_name(item, name)` | Renames an item. |
| `enable_item(item, enabled)` | Grays an item out (`false`) or back (`true`). A grayed-out item can't be chosen. |
| `check_item(item, checked)` and `check_item_state(item)` | Set and read the check mark. |
| `remove_item(item)` | Removes an item, a separator or a command item. Every item after it moves up one, so update the indexes you kept. |
| `clear_all_items()` | Removes every item. |

```rust,ignore
// Gray an item out, and back.
menu.enable_item(item, false);
menu.enable_item(item, true);
```

## The Aircraft Menu

A plugin that comes with an aircraft (installed in the aircraft's [`plugins` folder](./Glossary.md#plugins-folder)) can add a menu for that aircraft. `get_aircraft_menu_id()` returns X-Plane's aircraft menu, or `None` for any other plugin. X-Plane shows the aircraft menu only once something has been added to it. It works like the Plugins menu:

```rust,ignore
// Only a plugin loaded with the user's aircraft gets the aircraft menu.
let Some(aircraft_menu) = get_aircraft_menu_id() else {
    return;
};
let parent_item = match append_item_to(aircraft_menu, "My aircraft") {
    // ...
};
match Menu::create_with_handler("My aircraft", Some(aircraft_menu), parent_item.as_raw(), |item| {
    log!("menus: chose {item:?}\n");
}) {
    // ...
}
```

## Removing the Menu

```rust,ignore
fn plugin_stop(&mut self) {
    // Destroy the submenu, then remove the item it hung from: destroying a submenu doesn't.
    self.menu = None;
    if let Some((plugins_menu, parent_item)) = self.plugins_menu_item.take() {
        remove_item_from(plugins_menu, parent_item);
    }
}
```

Dropping the `Menu` destroys the submenu and frees its handler. You may drop it inside its own handler, for example for a **Remove this menu** item, as `ex7_menus` has. The submenu goes, and its handler is leaked rather than freed, with a line in `Log.txt`.

**Destroying the submenu doesn't remove its item in the Plugins menu.** The item you added with `append_item_to` isn't part of your `Menu`. Remove it with `remove_item_from`, using the index `append_item_to` returned. That matters most with **Reload this plugin**, because the reloaded plugin adds the item again.
