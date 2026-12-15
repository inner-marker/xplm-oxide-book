# Barebones Plugin

This chapter builds the smallest plugin that X-Plane will load. It shows up in **Plugins → [Plugin Admin](./Glossary.md#plugin-admin)**, writes one line to the log, and does nothing else. Every later chapter starts from it.

The library's matching example is [`ex1_bare_bones`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex1_bare_bones.rs).

## Create the Crate

A plugin is a Rust library, not a program. Create one with:

```sh
cargo new --lib barebones_plugin
```

Then make its `Cargo.toml` look like this:

```toml
[package]
name = "barebones_plugin"
version = "0.1.0"
edition = "2024"

[lib]
crate-type = ["cdylib"]

[dependencies]
xplm-oxide = "0.1"
```

**X-Plane loads plugins as dynamic libraries.** That's a `.dylib` on macOS, a `.dll` on Windows and a `.so` on Linux. X-Plane calls functions in them by their C names. [`cdylib`](./Glossary.md#cdylib) tells Cargo to build that kind of library.

**A plugin needs the X-Plane version of the newest function it calls.** With its default [features](./Glossary.md#cargo-feature), `xplm-oxide` gives you every wrapper up to XPLM 4.4. This plugin only logs, so it runs on any X-Plane 12. The features are explained in [X-Plane versions and Cargo features](https://github.com/inner-marker/xplm-oxide#x-plane-versions-and-cargo-features).

**You can also depend on the repository.** To try changes that haven't been released yet, use `xplm-oxide = { git = "https://github.com/inner-marker/xplm-oxide" }`. What has changed since the last release is under "Unreleased" in the [CHANGELOG](https://github.com/inner-marker/xplm-oxide/blob/master/CHANGELOG.md).

## The Code

Replace `src/lib.rs` with:

```rust,no_run
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Barebones Plugin in Rust",
    signature = "com.example.barebones",
    description = "A plugin that loads and logs a line, and nothing else."
)]
#[derive(Default)]
pub struct BareBonesPlugin;

impl Plugin for BareBonesPlugin {
    fn plugin_start(&mut self) {
        log!("barebones: started\n");
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

That's the whole plugin. The rest of this chapter goes through it part by part, then builds and installs it.

## The Prelude

```rust,ignore
use xplm_oxide::prelude::*;
```

The [prelude](./Glossary.md#prelude) brings in everything a plugin usually needs: the `#[xplm_plugin]` [attribute](./Glossary.md#attribute), the `Plugin` [trait](./Glossary.md#trait), the logging macros, and the wrappers for each part of the [SDK](./Glossary.md#sdk). Every sample in this book starts with this line.

## The Plugin Struct

```rust,ignore
#[xplm_plugin(
    name = "Barebones Plugin in Rust",
    signature = "com.example.barebones",
    description = "A plugin that loads and logs a line, and nothing else."
)]
#[derive(Default)]
pub struct BareBonesPlugin;
```

A plugin written with `xplm-oxide` is a struct, the [plugin struct](./Glossary.md#plugin-struct). Anything the plugin keeps while it runs (a [flight loop](./Glossary.md#flight-loop), a [dataref](./Glossary.md#dataref), a window) becomes a field of this struct. This one keeps nothing, so it has no fields. You can give it any name.

The `#[xplm_plugin(...)]` attribute is what makes the struct a plugin. It takes these arguments:

| Argument | What it's for |
| --- | --- |
| `name` | The name shown in **Plugin Admin**. It mustn't be empty. |
| `signature` | The plugin's unique ID. Other plugins find yours by it. It must be reverse-DNS style, with at least two parts separated by dots, using letters, digits, `-` and `_` (for example, `com.example.barebones`). Use a domain you own, so it can't clash with someone else's plugin. |
| `description` | One line, shown in **Plugin Admin**. |
| `new` (optional) | A function that builds the struct, for example `new = MyPlugin::new`. Without it, the struct is built with `Default::default()`, which is why this one has `#[derive(Default)]`. The [Flight Loops](./3_Flight_Loops.md) chapter uses `new`. |

The strings are checked when the plugin compiles. A [signature](./Glossary.md#signature) that isn't reverse-DNS, or a string longer than X-Plane's 255-byte limit, is a compile error rather than a surprise in X-Plane.

**The attribute writes X-Plane's entry points for you.** X-Plane talks to a plugin through five C functions with fixed names, its [entry points](./Glossary.md#entry-point): `XPluginStart`, `XPluginStop`, `XPluginEnable`, `XPluginDisable` and `XPluginReceiveMessage`. Each one the attribute writes calls the matching method of your `Plugin` trait. On the way, it does these things:

- It reports the name, signature and description to X-Plane.
- It starts the plugin's log file (see [Logging](#logging)).
- It turns on [native paths](./Glossary.md#native-paths), so the file paths X-Plane gives you work with Rust's `std::fs`. Without them, X-Plane on macOS uses old-style `Disk:Folder:` paths.
- It catches any [panic](./Glossary.md#panic) in your code and logs it. A panic that reached X-Plane would crash the simulator.

It also stores the struct where your [callbacks](./Glossary.md#callback) can reach it later. The [Flight Loops](./3_Flight_Loops.md) chapter shows how.

## The `Plugin` Trait

```rust,ignore
impl Plugin for BareBonesPlugin {
    fn plugin_start(&mut self) {
        log!("barebones: started\n");
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

The `Plugin` trait has five methods, and you must write all five, even if they're empty. X-Plane calls them at these points:

| Method | When X-Plane calls it | Use it to |
| --- | --- | --- |
| `plugin_start` | Once, when X-Plane loads the plugin (at startup, or when plugins are reloaded). | Find datarefs and [commands](./Glossary.md#command), create flight loops and menus. |
| `plugin_enable` | Just after `plugin_start`, and again each time the user enables the plugin in **Plugin Admin**. | Start anything that should only run while the plugin is [enabled](./Glossary.md#enabled-and-disabled). |
| `plugin_disable` | When the user disables the plugin, and before `plugin_stop`. | Stop what `plugin_enable` started. |
| `plugin_stop` | Once, when X-Plane unloads the plugin (when it quits, or reloads plugins). | Clean up. After this, the struct is dropped. |
| `plugin_receive_message` | When X-Plane or another plugin sends this plugin a message, for example "an aircraft was loaded". | React to events in the simulator. |

**A disabled plugin keeps what it created.** While a plugin is disabled, X-Plane stops calling its callbacks, but anything it created stays. For example, `ex22_avionics` creates its cockpit device in `plugin_enable` and removes it in `plugin_disable`. If it kept the device while disabled, the device would stay on screen showing its last picture.

**You rarely have to clean up by hand.** `xplm-oxide`'s [handles](./Glossary.md#handle) (a `FlightLoop`, a `Menu`, a `Window`, …) unregister themselves when they're dropped. `xplm-oxide` drops the plugin struct right after `plugin_stop`, so a handle kept in a field is cleaned up then.

`plugin_receive_message` gets a `PluginMessage`. It holds who sent it (`from`), what it is (`message`, a number), and optional data. X-Plane's own messages can be decoded with `XPLMMessage::from_raw`, as `ex15_planes` does. This plugin ignores them all.

**`MINIMUM_SDK` sets the oldest X-Plane a plugin starts on.** It's a constant in the trait. This plugin leaves it at its default, `SdkVersion::V400` (any X-Plane 12). A plugin that needs a newer X-Plane sets it. On an older X-Plane, the plugin then refuses to start, and writes a line in [`Log.txt`](./Glossary.md#logtxt) that says why. See [X-Plane versions and Cargo features](https://github.com/inner-marker/xplm-oxide#x-plane-versions-and-cargo-features).

## Logging

```rust,ignore
log!("barebones: started\n");
```

X-Plane doesn't show a plugin's standard output, so `println!` goes nowhere. Log with `xplm-oxide`'s macros instead. They take the same arguments as `format!`:

| Macro | Writes to |
| --- | --- |
| `log!` | Both of the files below (the default). |
| `log_xplane!` | X-Plane's `Log.txt`, in the `X-Plane 12` folder. |
| `log_plugin!` | The plugin's own log file, named after its signature (here `com.example.barebones_plugin_log.txt`). |
| `log_to!(LogDestination::Both, ...)` | The destination you name. |

End each message with `\n`, because the macros don't add a new line for you. `Log.txt` is one file shared with X-Plane and every other plugin. Start each message with the plugin's name, so your lines are easy to find there.

## Build and Install

X-Plane looks for plugins in a [`plugins` folder](./Glossary.md#plugins-folder), laid out as `<name>/<platform>/<name>.xpl`. The `.xpl` file is the library Cargo built, renamed. There are two ways to put it there.

### By Hand

Build the plugin:

```sh
cargo build --release
```

Then copy the library from `target/release/` into X-Plane, renamed:

| Platform | Cargo builds | Install it as |
| --- | --- | --- |
| macOS | `libbarebones_plugin.dylib` | `X-Plane 12/Resources/plugins/barebones_plugin/mac_x64/barebones_plugin.xpl` |
| Windows | `barebones_plugin.dll` | `X-Plane 12/Resources/plugins/barebones_plugin/win_x64/barebones_plugin.xpl` |
| Linux | `libbarebones_plugin.so` | `X-Plane 12/Resources/plugins/barebones_plugin/lin_x64/barebones_plugin.xpl` |

`Resources/plugins/` loads the plugin for every flight. A plugin can also live in an aircraft's folder (`Aircraft/<aircraft>/plugins/`) or a scenery package's (`Custom Scenery/<package>/plugins/`), and then it's loaded only with that aircraft or scenery.

<div class="warning">

On macOS, overwriting a plugin that X-Plane has loaded crashes X-Plane. Copy the new file next to it under another name, then rename it over the old one.

</div>

### With `cargo xplm-install`

`xplm-oxide` comes with a Cargo command that builds the plugin and installs it in one step. Install the command once:

```sh
cargo install --git https://github.com/inner-marker/xplm-oxide cargo-xplm-install
```

Then, in your plugin's folder:

```sh
cargo xplm-install --release --global
```

`--global` installs into `Resources/plugins/`. Without it, the command asks whether to install globally, into an aircraft, or into a scenery package. It finds X-Plane by itself, and prints which one it chose and why. Replacing a plugin that X-Plane has loaded is safe on macOS.

It isn't on crates.io yet, and so far it's been tried with X-Plane on macOS only. Its options and limits are in the [`cargo-xplm-install` README](https://github.com/inner-marker/xplm-oxide/blob/master/crates/cargo-xplm-install/README.md). The appendix [Building, Installing and Shipping](./Appendix_Building_and_Shipping.md) covers the command, X-Plane versions and shipping in full.

## Check That It Loaded

1. Restart X-Plane. X-Plane loads plugins only at startup, or when you reload them.
2. Open **Plugins → Plugin Admin**. "Barebones Plugin in Rust" should be in the list, enabled.
3. Open `X-Plane 12/Log.txt` and search for `barebones: started`.

If the plugin isn't in **Plugin Admin**, look in `Log.txt` for an error about loading it. A plugin in the wrong folder, or with the wrong name, isn't loaded at all.
