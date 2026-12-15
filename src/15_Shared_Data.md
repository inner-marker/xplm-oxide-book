# Shared Data

Shared data is a [dataref](./Glossary.md#dataref) that no plugin owns. Any plugin can share it by name, and then read it, write it, and be told when it changes. It's the simplest way for plugins to keep one value in common, such as a setting several of your plugins follow.

This chapter's sample is two small plugins. One changes a shared counter from a menu, and the other is told about each change and logs it. Shared data works on any X-Plane 12. The library's matching example is [`ex14_shared_data`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex14_shared_data.rs), which does both in one plugin.

This chapter assumes you've read [Datarefs](./4_Datarefs.md).

## What Shared Data Is

- **No plugin owns it.** X-Plane creates the data when the first plugin shares its name. Plugins can load in either order. Whichever comes first creates the data, and the others share the same one.
- **It's an ordinary dataref.** Once shared, it's read and written like any other, with a typed handle such as `DataRefInt::find(shared.name())`. Plugins that don't share it can find it by name and use it too. They aren't told when it changes.
- **Sharers must agree on the type.** Every plugin sharing a name must share it as the same type. Sharing a name that exists with another type fails with `ShareError::TypeMismatch`.
- **It outlives the sharers.** The library's docs say the data stays in X-Plane, with its value, after every plugin has unshared it.

Pick a name that's yours, as for any dataref you make. Never use `sim/`, which is X-Plane's.

## The Code

The writer:

```rust,no_run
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
```

The watcher:

```rust,no_run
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
```

Each is a plugin of its own, so build and install both (see the [appendix](./Appendix_Building_and_Shipping.md)). In X-Plane, choose **Plugins → Counter Writer → Increment the shared counter** a few times. [`Log.txt`](./Glossary.md#logtxt) shows each change twice, once from each plugin:

```text
writer: set the counter to 1
watcher: the counter is now 1
```

The watcher's line comes first, because X-Plane calls the watcher while the writer is still inside `set`.

## Sharing

There are three ways to share, all of which return a `SharedData` [handle](./Glossary.md#handle):

| Call | Told about changes |
| --- | --- |
| `SharedData::share(name, data_type)` | No. The writer uses this. |
| `SharedData::share_with_callback(name, data_type, closure)` | Yes. The [closure](./Glossary.md#closure) runs. |
| `SharedData::share_plugin_fn::<T>(name, data_type, T::method)` | Yes. The method runs on the [plugin struct](./Glossary.md#plugin-struct). The watcher uses this. |

`data_type` is a `DataRefType`, one of `Int`, `Float`, `Double`, `IntArray`, `FloatArray` or `ByteArray`. The calls fail with a `ShareError`:

| Error | Why |
| --- | --- |
| `NameContainsNul` | The name has a NUL byte in it. |
| `UnsupportedType` | `DataRefType::Unknown`, which can't be shared. |
| `TypeMismatch` | The name is already shared as another type. |

After sharing, find the data with the typed handle for its type. Sharing created it if no one had, so `find` succeeds.

## Being Told about Changes

The watcher's `on_change` runs each time any plugin writes the counter. It reads the new value itself, because the callback isn't given it.

X-Plane 12.4.4 does two things the [SDK](./Glossary.md#sdk)'s headers don't say ([SDK discrepancy 4](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#4-who-is-notified-of-a-shared-data-change)):

- **The callback runs straight away, inside the write,** before `set` returns. That's why the watcher's log line comes before the writer's.
- **A plugin is told about its own writes,** not only other plugins' writes.

Together these matter for `share_plugin_fn`. If a plugin writes the data from one of its own [callbacks](./Glossary.md#callback) (a menu [handler](./Glossary.md#handler), a [flight loop](./Glossary.md#flight-loop)), its plugin struct is in use when the notification arrives. The notification can't reach it (`StateError::Busy`), so it's logged and skipped.

That's why the sample is split the way it is:

- The **watcher** never writes the counter, so its plugin struct is always free when it's told, and `share_plugin_fn` works.
- The **writer** shares without a callback. If it wanted to be told too, it would use `share_with_callback` with a closure that needs nothing from the plugin struct, as `ex14_shared_data` does:

```rust,ignore
fn with_closure() -> Result<SharedData, ShareError> {
    // A callback that needs nothing from the plugin struct: it finds the counter by name.
    SharedData::share_with_callback("example/shared/counter", DataRefType::Int, || {
        if let Ok(counter) = DataRefInt::find("example/shared/counter") {
            log!("shared: the counter is now {}\n", counter.get());
        }
    })
}
```

## Arrays

A shared array starts with **one** element, and grows to fit what's written past its end ([SDK discrepancy 5](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#5-shared-array-size)):

```rust,ignore
fn shared_array() -> Result<SharedData, String> {
    let shared = SharedData::share("example/shared/levels", DataRefType::FloatArray)
        .map_err(|err| err.to_string())?;
    let levels = DataRefFloatArray::find(shared.name()).map_err(|err| err.to_string())?;
    // A new shared array has one element. Writing three makes it three long.
    levels.set(&[0.25, 0.5, 0.75], 0).map_err(|err| err.to_string())?;
    let values = levels.get(0, 8);
    log!("shared: levels has {} values\n", values.len());
    Ok(shared)
}
```

So a plugin reading a shared array can't count on its length. It may be shorter than expected until some plugin writes the whole array. Plugins sharing one should agree on its length as well as its type.

## Unsharing

**Dropping the `SharedData` handle unshares** the data, and stops its callback. The data itself stays for the other plugins. In `plugin_stop`, both samples drop their `DataRefInt` and then the `SharedData`.

X-Plane's unshare call returns "failed" for data shared without a callback, though it did unshare it ([SDK discrepancy 3](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#3-xplmunsharedata-returns-false-without-a-callback)). The library knows, and logs a failure only for data shared with a callback. You don't need to do anything.

Don't drop a `SharedData` inside its own callback. The data is unshared, but the callback is leaked (kept in memory for good) rather than freed while it runs. Create, use and drop it on the [main thread](./Glossary.md#main-thread).

## Which to Use

| | Who owns it | Told about changes | Use it for |
| --- | --- | --- | --- |
| A stored dataref ([Datarefs](./4_Datarefs.md#creating-a-dataref)) | Your plugin, and it goes when you drop it | No | A value your plugin publishes for others to read |
| A published dataref ([Datarefs Backed by Closures](./14_Datarefs_Backed_by_Closures.md)) | Your plugin | Your write closure runs | A computed value, or a setting whose writes you check |
| Shared data (this chapter) | No one | Every sharer with a callback | One value several plugins keep in common |
| A [message](./Glossary.md#message) ([Other Plugins](./16_Other_Plugins.md#messages)) | n/a | The receiver runs | Asking another plugin to do something now |

## What Hasn't Been Tried

`ex14_shared_data` has been run in X-Plane 12.4.4 on macOS, and the library's test bench checks that a change made by one plugin reaches another. This chapter's two plugins and its fragments have been compiled, not run.
