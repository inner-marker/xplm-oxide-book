# Glossary

The words this book uses in a particular sense. Some are X-Plane's, some are Rust's, and some are `xplm-oxide`'s. Each chapter links a term here the first time it uses it.

## X-Plane Terms

### Avionics Device

A cockpit screen, such as a GPS, a PFD or a CDU. X-Plane draws it on the aircraft's 3D panel and in a pop-up window. A plugin can draw over X-Plane's own devices or create new ones. See [Avionics Devices](./13_Avionics_Devices.md).

### Bezel

The frame around an [avionics device](#avionics-device)'s screen, with its buttons and knobs. A plugin's own device can draw one, and it shows only in the device's pop-up window. See [Screen and Bezel](./13_Avionics_Devices.md#screen-and-bezel).

### Boxel

X-Plane's unit for positions and sizes in its user interface. A boxel is a pixel at 100% interface scale, and two pixels at 200%, so windows keep their size next to X-Plane's own. See [Windows](./9_Windows.md#where-a-window-goes).

### Command

A named action in X-Plane, such as `sim/flight_controls/landing_gear_toggle`. Keys, joystick buttons and cockpit switches run commands, and so can plugins. See [Commands](./5_Commands.md).

### Command Phase

The part of a command's press that a [handler](#handler) is called for. It's `Begin` (pressed), `Continue` (held down) or `End` (released).

### Dataref

A named value in X-Plane, such as `sim/flightmodel/position/elevation` (the aircraft's elevation). Plugins read and write datarefs, and can create their own. See [Datarefs](./4_Datarefs.md).

### Enabled and Disabled

A loaded plugin is either enabled (running) or disabled. The user switches between them in [Plugin Admin](#plugin-admin). X-Plane doesn't call a disabled plugin's [callbacks](#callback), but anything the plugin created stays.

### Entry Point

One of the five C functions X-Plane calls in every plugin, `XPluginStart`, `XPluginStop`, `XPluginEnable`, `XPluginDisable` and `XPluginReceiveMessage`. In `xplm-oxide`, [`#[xplm_plugin]`](#attribute) writes them for you, and each one calls a method of the [`Plugin` trait](#trait).

### Flight Loop

A [callback](#callback) that X-Plane runs during its frame, on a schedule you choose. It can run every frame, every few seconds, or not at all until you schedule it. See [Flight Loops](./3_Flight_Loops.md).

### Flight Model

X-Plane's physics, the part of each frame that works out how the aircraft moves. A flight loop runs either right before it or right after it (its *phase*).

### Frame

One picture of X-Plane's display. X-Plane draws many frames a second (about 17 ms each at 60 frames a second) and runs plugins' callbacks during each one, so a slow callback holds up the frame. See [Background Threads](./24_Background_Threads.md#why-a-thread).

### Hot Key

A key combination that runs a plugin's [closure](#closure) whatever window has the keyboard, such as Shift+F8. Plugin hot keys don't appear in X-Plane's keyboard settings. See [Windows](./9_Windows.md#hot-keys).

### In-Sim

Inside the running simulator. Something "checked in-sim" was tried in X-Plane itself, not only compiled.

### Instance

One copy of a loaded [object](#object), shown at one place in the 3D world. One object can have many instances, each placed, and animated, on its own. See [3D Objects](./23_3D_Objects.md#instances).

### Key Sniffer

A [callback](#callback) that sees key presses before X-Plane acts on them, and can pass each one on or stop it. See [Windows](./9_Windows.md#key-sniffers).

### Keyboard Focus

Which window gets the keys. Normally X-Plane has it, and keys run its commands. A plugin window can take it while the user types, and should give it back. See [Windows](./9_Windows.md#the-keyboard).

### Local Coordinates

X-Plane's coordinates for the 3D world, in meters from a local origin near the aircraft, with +x east, +y up and +z south. The camera, objects and instances use them. X-Plane moves the origin as you fly, so keep places as latitude, longitude and elevation, and convert with `world_to_local_coordinates`. See [Camera](./17_Camera.md#placing-the-camera-near-the-aircraft).

### Log.txt

X-Plane's log file, in the `X-Plane 12` folder. X-Plane and every plugin write to it, so start each of your lines with your plugin's name. It's the first place to look when a plugin doesn't load or doesn't work.

### Main Thread

The thread X-Plane runs plugins on. X-Plane calls every entry point and callback there, one at a time, and the SDK's functions may be called only from it. See [Plugin State and Messages](./7_Plugin_State_and_Messages.md#where-the-plugin-struct-lives).

### Message

A notice X-Plane or another plugin sends a plugin, such as "an aircraft was loaded". It arrives in `plugin_receive_message`. See [Plugin State and Messages](./7_Plugin_State_and_Messages.md#messages-from-x-plane).

### Native Paths

File paths in the operating system's own form, for example `/Users/pilot/X-Plane 12/` on macOS. Without them, X-Plane gives macOS plugins old-style `Macintosh HD:Users:pilot:X-Plane 12:` paths, which Rust's `std::fs` can't use. [`#[xplm_plugin]`](#attribute) turns native paths on.

### Object

A 3D model in X-Plane's OBJ file format, such as a cone, a sign or a hangar. A plugin loads one with `load_object` and shows it with [instances](#instance). See [3D Objects](./23_3D_Objects.md#loading-an-object).

### Orphaned Dataref

A dataref whose plugin has unloaded. Handles to it still work, but it reads as `0` and can't be written, until a plugin creates it again.

### Panel Graphics

X-Plane's drawing API for plugin windows and instruments, new in X-Plane 12.4.4. It draws shapes, lines, text and images in a draw callback. See [Panel Graphics](./11_Panel_Graphics.md).

### Plugin

A dynamic library that X-Plane loads, with the file extension `.xpl`. It runs inside X-Plane, on X-Plane's main thread, and talks to X-Plane only through the [SDK](#sdk).

### Plugin Admin

X-Plane's window for plugins, under **Plugins → Plugin Admin**. It lists every loaded plugin by name, and lets the user enable or disable each one.

### Plugins Folder

A folder named `plugins` that X-Plane loads plugins from. There's one in `X-Plane 12/Resources/`, loaded for every flight. An aircraft or a scenery package can have its own, loaded only with it. Each plugin is a folder inside, laid out as `<name>/<platform>/<name>.xpl`.

### Pop-Out Window

A plugin window moved out of X-Plane's window into a window of its own from the operating system, which the user can put on another monitor. See [Windows](./9_Windows.md#changing-the-window-windowref).

### SDK

X-Plane's Software Development Kit, the C functions X-Plane offers plugins and the header files that describe them. Its functions start with `XPLM` (X-Plane Plugin Manager), for example `XPLMFindDataRef`. `xplm-oxide` wraps them in safe Rust. This book follows SDK 4.4.0 (XPLM 4.4, release 4.4.0-r2), which comes with X-Plane 12.4.4.

### SDK Level

A version of the SDK, written XPLM 4.0, 4.1, … 4.4. Each X-Plane version supports a level, and each level adds functions. A plugin needs the X-Plane version of the newest function it calls. In `xplm-oxide`, the levels above 4.0 are [Cargo features](#cargo-feature) (`xplm410` … `xplm440`). See [X-Plane versions and Cargo features](https://github.com/inner-marker/xplm-oxide#x-plane-versions-and-cargo-features).

### Signature

A plugin's unique ID, such as `com.example.barebones`. Other plugins find yours by its signature. It's reverse-DNS style, your domain backwards, then the plugin's name.

### Texel

A pixel of a texture, a picture X-Plane draws onto something, such as an [avionics device](#avionics-device)'s screen. X-Plane scales the picture to fit, so a texel may cover more or fewer pixels on your monitor. See [Screen and Bezel](./13_Avionics_Devices.md#screen-and-bezel).

### Widget

One of X-Plane's own controls, such as a window, button, text field, check box or slider, in X-Plane's widget style. Widgets form a tree, with a window at the root. See [Widgets](./12_Widgets.md).

## Rust Terms

These are standard Rust. The [Rust Book](https://doc.rust-lang.org/book/) explains each one at length.

### Arc and Atomics

Ways to share a value between [threads](#thread). `Arc` ("atomically reference-counted") gives several threads a handle to the same value, and `Arc::clone` makes another handle, not a copy. Atomic types such as `AtomicBool` can be read and changed by several threads at once, safely. See [Background Threads](./24_Background_Threads.md#step-3-make-a-stop-flag).

### Attribute

The `#[...]` written above an item, such as `#[derive(Default)]`. `#[xplm_plugin(...)]` is an attribute macro. It reads the struct below it and writes more code, here the plugin's [entry points](#entry-point).

### Cargo Feature

An optional part of a crate, turned on in `Cargo.toml`. `xplm-oxide` uses features for the [SDK levels](#sdk-level) (`xplm410` … `xplm440`, all on by default) and for Dear ImGui windows (`imgui`, off by default).

### cdylib

A Cargo crate type, a dynamic library with C-style functions that programs written in other languages (such as X-Plane) can load. Every plugin crate has `crate-type = ["cdylib"]`.

### Channel

A one-way pipe between [threads](#thread), from `std::sync::mpsc`. One end sends values, and the other receives them. A plugin's worker thread sends its results down a channel to the main thread. See [Background Threads](./24_Background_Threads.md#step-2-make-a-channel).

### Closure

A function written inline, such as `|phase| { ... }`, that can capture (borrow or own) values from around it. Some `xplm-oxide` functions take a closure as a [callback](#callback).

### Option and Result

`Option<T>` is a value that may be missing, either `Some(value)` or `None`. `Result<T, E>` is the outcome of something that can fail, either `Ok(value)` or `Err(error)`. Plugin struct fields are often `Option`s, filled in `plugin_start`. Most `xplm-oxide` calls that ask X-Plane for something return a `Result`.

### Panic

Rust's way of stopping when something goes wrong that the code didn't handle, for example `unwrap()` on an `Err`. A panic that reached X-Plane would crash it, so `xplm-oxide` catches panics at every [entry point](#entry-point) and callback and logs them. Better still, don't panic. Handle every `Result`.

### Prelude

A module that re-exports what you usually need, so one `use` brings it all in. Every sample in this book starts with `use xplm_oxide::prelude::*;`.

### Rc and Cell

Standard library types that let several closures on one thread share a value. `Rc<T>` is a pointer whose clones all point to the same value, which lives until the last clone is dropped. `Cell<T>` lets you change a value through a shared reference, and `RefCell<T>` does the same for values you borrow. For threads, see [Arc and Atomics](#arc-and-atomics). See [Where the State Lives](./14_Datarefs_Backed_by_Closures.md#where-the-state-lives).

### Thread

A line of code running alongside others. X-Plane calls plugins on its [main thread](#main-thread). A plugin can start threads of its own for slow work, but only the main thread may call the SDK. See [Background Threads](./24_Background_Threads.md).

### Trait

A set of methods that a type promises to have. The `Plugin` trait is the five methods X-Plane needs, `plugin_start`, `plugin_stop`, `plugin_enable`, `plugin_disable` and `plugin_receive_message`.

## `xplm-oxide` Terms

### Callback

A function of yours that X-Plane calls, rather than your own code, such as a flight loop, a command handler or a menu click. You give it to X-Plane when you register it, and X-Plane calls it when the time comes.

### Handle

A value that stands for something in X-Plane, so your code can use it. `xplm-oxide` wraps each of X-Plane's opaque handles in a Rust type, such as `FlightLoop`, `DataRefDouble` or `CommandHandler`.

Many handles own what they stand for. Dropping the handle removes the thing in X-Plane, so handles are kept in fields of the [plugin struct](#plugin-struct). Some, such as `Command`, are only references, and dropping them changes nothing.

### Handler

A [callback](#callback) that runs when something happens. In this book, it's usually a command handler, a callback that X-Plane runs when a command runs.

### Immediate Mode

A way of building a user interface where your code describes the whole window again every frame, and a widget's return value is its answer. For example, a button returns `true` on the frame it's clicked. Dear ImGui works this way. See [Dear ImGui](./10_Dear_ImGui.md#immediate-mode).

### Plugin Struct

Your struct marked with [`#[xplm_plugin]`](#attribute). It *is* your plugin. `xplm-oxide` builds it when X-Plane loads the plugin, calls its [`Plugin` trait](#trait) methods, and drops it after `plugin_stop`. Anything the plugin keeps while it runs is a field of it.

### Re-Entrant Call

A callback that X-Plane runs while your plugin is still inside another one, because your code called X-Plane and X-Plane called back before returning. The plugin struct is still in use, so [`with_state`](#with_state) gives `StateError::Busy`. See [Commands](./5_Commands.md#when-your-own-handler-doesnt-run).

### with_state

The method [`#[xplm_plugin]`](#attribute) adds to your plugin struct, so callbacks can reach it, as in `MyPlugin::with_state(|plugin| ...)`. It gives the closure `&mut` the plugin struct, or a `StateError` if it can't. The `*_plugin_fn` and `*_plugin_handler` helpers call it for you.
