# Other Plugins

X-Plane runs many plugins side by side. This chapter shows how to find the other plugins, read what they are, turn them on and off, and send them [messages](./Glossary.md#message). It also covers the [SDK](./Glossary.md#sdk)'s optional features, and reloading every plugin.

Everything here works on any X-Plane 12. The library's examples that use it are [`ex14_shared_data`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex14_shared_data.rs), which takes a message from another plugin, and the test bench ([`ex0_testbench`](https://github.com/inner-marker/xplm-oxide/tree/master/examples/ex0_testbench)), which sends it.

This chapter assumes [Plugin State and Messages](./7_Plugin_State_and_Messages.md), which covers X-Plane's own messages and the busy plugin struct.

## The Code

```rust,no_run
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
```

**Plugins → Other Plugins** has two items:

- **List plugins** writes a line to [`Log.txt`](./Glossary.md#logtxt) for every loaded plugin, such as `other: 3: Other Plugins in Rust (com.example.other-plugins), enabled, ...` followed by the plugin's file.
- **Send a message to myself** writes three lines, in this order:

```text
other: sending to plugin 3
other: hello number 1 from plugin 3
other: sent
```

The receiver's line comes between the other two. The message is delivered, and `plugin_receive_message` has run, before `send_plugin_message` returns. (Your plugin's number will differ.)

## Plugin IDs

X-Plane gives every loaded plugin a number, its **plugin ID** (`XPLMPluginID`, an `i32`). The functions in this chapter take one. An ID stays the same until the plugin is unloaded. A plugin may get a different ID each time it's loaded, including when the user's aircraft (with its plugins) is reloaded. So find a plugin by its signature when you need it, rather than keeping its number.

| Function | Gives |
| --- | --- |
| `get_plugin_id()` | Your own plugin's ID. |
| `find_plugin_by_signature(signature)` | The plugin with that [signature](./Glossary.md#signature), the usual way to find another plugin. |
| `find_plugin_by_path(path)` | The plugin whose file (the `.xpl`) is at that full path. |
| `count_plugins()` | How many plugins are loaded, [enabled](./Glossary.md#enabled-and-disabled) or not. |
| `get_plugin_by_index(index)` | The plugin at `index`, from 0 to `count_plugins() - 1`, in no particular order. |

The `find_*` functions give `XPLM_NO_PLUGIN_ID` when there's no such plugin. Check for it, as `send_to_myself` does. `XPLM_PLUGIN_XPLANE` is X-Plane itself, the sender of X-Plane's own messages.

## What a Plugin Is

`get_plugin_info(id)` gives a `PluginInfo`, with the plugin's `name`, `path` (its `.xpl` file), `signature` and `description`. The name, signature and description are what its `#[xplm_plugin]` (or its C code) gave X-Plane.

**Don't ask about your own plugin during `plugin_start`.** X-Plane learns a plugin's name, signature and description only when its startup returns, so asking about yourself then fails ([SDK discrepancy 7](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#7-xplmgetplugininfo-for-yourself-during-xpluginstart)). To find your own files then, use `plugin_folder()` (the folder your plugin was installed in) or `plugin_path(get_plugin_id())` (your `.xpl` file). The library checked that `plugin_folder()` works in `plugin_start`.

`get_plugin_info` fails with `PluginError::PluginInfoUnavailable` when X-Plane has no information. `PluginError` can't be formatted with `{err}`, so the sample logs it with `{err:?}`.

`is_plugin_enabled(id)` says whether the plugin is enabled.

Here's another plugin, found by its file:

```rust,ignore
fn by_path_and_info() {
    let me = get_plugin_id();
    if let Ok(info) = get_plugin_info(me) {
        let same = find_plugin_by_path(&info.path);
        log!("other: found myself by path: {}\n", same == me);
    }
}
```

## Enabling and Disabling Other Plugins

```rust,ignore
fn enable_and_disable(other: XPLMPluginID) {
    if is_plugin_enabled(other) {
        disable_plugin(other);
    } else if let Err(err) = enable_plugin(other) {
        log!("other: plugin {other} wouldn't enable: {err:?}\n");
    }
}
```

- `disable_plugin(id)` disables a plugin, as the user can in [Plugin Admin](./Glossary.md#plugin-admin). It gives no result, because the SDK doesn't say whether it worked.
- `enable_plugin(id)` enables it again. It fails (with `PluginError::PluginInfoUnavailable`, despite the name) if the plugin refuses, as one can by failing in its own `plugin_enable`.

These change something the user controls, so use them with care. For example, a suite of your own plugins might turn one part off.

## Messages

A message is a number, sent to one plugin or to all of them. The receiver's `plugin_receive_message` runs with a `PluginMessage`. `msg.message` is the number, `msg.from` the sender's plugin ID, and `msg.data` what the sender lent (see below).

```rust,ignore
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
```

- **Pick numbers above `0x00FF_FFFF`.** Lower ones are X-Plane's own messages. Plugins that talk to each other must agree on what each number means, and on any data it carries. The library has no way to check.
- **`send_plugin_message(id, number, data)`** sends it. `None` sends no data. Rust then needs to be told a type for the missing data, which is what `::<()>` does.
- **Delivery is synchronous.** The receiver has run before `send_plugin_message` returns ([SDK discrepancy 10](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#10-xplmsendmessagetoplugin-delivery)). That's why the sample's `hello` line comes before `sent`.
- **To send to every plugin,** send to `XPLM_NO_PLUGIN_ID`. Every enabled plugin with a message [handler](./Glossary.md#handler) gets it:

```rust,ignore
fn broadcast() {
    // To every enabled plugin that has a message handler.
    send_plugin_message::<()>(XPLM_NO_PLUGIN_ID, SETTINGS_CHANGED, None);
}
```

### Sending to Yourself

A plugin can send a message to itself. But it arrives in `plugin_receive_message`, which needs the [plugin struct](./Glossary.md#plugin-struct). The code that sends it may already be using the plugin struct, for example a menu handler made with `create_with_plugin_handler`, a [flight loop](./Glossary.md#flight-loop) made with `create_plugin_fn`, or any code inside [`with_state`](./Glossary.md#with_state). Then the struct is busy, and the library logs the message and drops it. A message from a plugin may carry data that's valid only during the call, so it can't be kept for later ([Messages That Arrive While the Plugin Is Busy](./7_Plugin_State_and_Messages.md#messages-that-arrive-while-the-plugin-is-busy)).

That's why the sample's menu handler is a [closure](./Glossary.md#closure) (`Menu::create_with_handler`) that never touches the plugin struct. It needs to know which item was chosen, so the item indexes go in an `Rc<Cell<_>>` ([Rc and Cell](./Glossary.md#rc-and-cell)) that it shares with `create_menu`, filled in once the items exist.

Messages to *other* plugins don't have this problem, because their plugin structs are their own.

### Lending Data with a Message

The data is a value of yours, lent to the receivers for the call. Here a plugin asks another to add its count to a total:

```rust,ignore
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
```

The receiver gets a raw pointer in `msg.data`, and has to turn it back into the type the two plugins agreed on. Rust can't check that, so it takes an `unsafe` block, with a `// SAFETY:` comment saying why it's sound:

```rust,ignore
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
```

<div class="warning">

If the sender lends a different type from the one the receiver expects, the receiver reads garbage or crashes X-Plane. Write the agreed type down next to the message number, in both plugins. Send plain data (numbers, or a `#[repr(C)]` struct). A Rust `String` or `Vec` may not have the same layout in a plugin built by a different compiler.

</div>

**The pointer is valid only during the call.** It's valid while `plugin_receive_message` runs, and not after, so don't keep it.

## SDK Features

X-Plane has a few optional behaviors a plugin turns on or off for itself, called **features**. `XPLMFeature` lists those `xplm-oxide` knows:

| Feature | What it does |
| --- | --- |
| `UseNativePaths` | File paths in the operating system's own format. On by default, because `#[xplm_plugin]` turns it on. |
| `UseNativeWidgetWindows` | [Widgets](./12_Widgets.md#popping-out) in modern windows, which can pop out and scale. |
| `WantsDatarefNotifications` | Receive X-Plane's `DatarefsAdded` message when plugins add [datarefs](./Glossary.md#dataref). |
| `WantsReflections` | Draw [callbacks](./Glossary.md#callback) also called for reflections and shadows. They're OpenGL callbacks, which `xplm-oxide` doesn't wrap. |

```rust,ignore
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
```

- `is_supported()` says whether this X-Plane has the feature.
- `is_enabled()` and `set_enabled(on)` read and change it for your plugin. Both fail with a message (a plain `&str`) if it isn't supported.
- `enumerate_features()` lists every feature X-Plane has, by its SDK name, including any `xplm-oxide` doesn't list.

## Reloading Every Plugin

`reload_all_plugins()` disables and stops every plugin, then loads and starts them again, as when X-Plane starts. It happens after the callback that called it returns.

**X-Plane asks first.** It shows a dialog, "Please place your new plugin in the plugins folder. I will then reload all plugins.", and reloads when the user dismisses it ([SDK discrepancy 6](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#6-xplmreloadplugins-shows-a-dialog)). A plugin can't reload them silently.

To reload only your own plugin, use `reload_this_plugin`, which needs X-Plane 12.4.4 (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default). See [Menus](./8_Menus.md#reloading-the-plugin).

## What Hasn't Been Tried

The library's test bench has checked three things in X-Plane 12.4.4 on macOS. Messages are delivered synchronously, a plugin can send one to itself, and lent data reaches the receiver. This chapter's sample and fragments have been compiled, not run. In particular, that the closure menu handler lets the message through is read from the library's source, not tested.
