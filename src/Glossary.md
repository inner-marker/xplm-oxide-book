# Glossary

The words this book uses in a particular sense. Some are X-Plane's, some are Rust's, and some are xplm-oxide's. Each chapter links a term here the first time it uses it.

## X-Plane terms

### Avionics device

A cockpit screen, such as a GPS, a PFD or a CDU. X-Plane draws it on the aircraft's 3D panel and in a pop-up window. A plugin can draw over X-Plane's own devices or create new ones. See [Avionics Devices](./13_Avionics_Devices.md).

### Bezel

The frame around an [avionics device](#avionics-device)'s screen, with its buttons and knobs. A plugin's own device can draw one; it shows only in the device's pop-up window. See [Screen and bezel](./13_Avionics_Devices.md#screen-and-bezel).

### Boxel

X-Plane's unit for positions and sizes in its user interface. A boxel is a pixel at 100% interface scale, and two pixels at 200%, so windows keep their size next to X-Plane's own. See [Windows](./9_Windows.md#where-a-window-goes).

### Command

A named action in X-Plane, such as `sim/flight_controls/landing_gear_toggle`. Keys, joystick buttons and cockpit switches run commands, and so can plugins. See [Commands](./5_Commands.md).

### Command phase

The part of a command's press that a [handler](#handler) is called for: `Begin` (pressed), `Continue` (held down) or `End` (released).

### Dataref

A named value in X-Plane, such as `sim/flightmodel/position/elevation` (the aircraft's elevation). Plugins read and write datarefs, and can create their own. See [Datarefs](./4_Datarefs.md).

### Enabled and disabled

A loaded plugin is either enabled (running) or disabled. The user switches between them in [Plugin Admin](#plugin-admin). X-Plane doesn't call a disabled plugin's [callbacks](#callback), but anything the plugin created stays.

### Entry point

One of the five C functions X-Plane calls in every plugin: `XPluginStart`, `XPluginStop`, `XPluginEnable`, `XPluginDisable` and `XPluginReceiveMessage`. In xplm-oxide, [`#[xplm_plugin]`](#attribute) writes them for you, and each one calls a method of the [`Plugin` trait](#trait).

### Flight loop

A [callback](#callback) that X-Plane runs during its frame, on a schedule you choose: every frame, every few seconds, or not at all until you schedule it. See [Flight Loops](./3_Flight_Loops.md).

### Flight model

X-Plane's physics: the part of each frame that works out how the aircraft moves. A flight loop runs either just before it or just after it (its *phase*).

### Frame

One picture of X-Plane's display. X-Plane draws many frames a second (about 17 ms each at 60 frames a second) and runs plugins' callbacks during each one, so a slow callback holds up the frame. See [Background Threads](./24_Background_Threads.md#why-a-thread).

### Hot key

A key combination that runs a plugin's [closure](#closure) whatever window has the keyboard, such as Shift+F8. Plugin hot keys don't appear in X-Plane's keyboard settings. See [Windows](./9_Windows.md#hot-keys).

### In-sim

Inside the running simulator. Something "checked in-sim" was tried in X-Plane itself, not only compiled.

### Instance

One copy of a loaded [object](#object), shown at one place in the 3D world. One object can have many instances, each placed, and animated, on its own. See [3D Objects](./23_3D_Objects.md#instances).

### Key sniffer

A [callback](#callback) that sees key presses before X-Plane acts on them, and can pass each one on or stop it. See [Windows](./9_Windows.md#key-sniffers).

### Keyboard focus

Which window gets the keys. Normally X-Plane has it, and keys run its commands. A plugin window can take it while the user types, and should give it back. See [Windows](./9_Windows.md#the-keyboard).

### Local coordinates

X-Plane's coordinates for the 3D world, in metres from a local origin near the aircraft: +x is east, +y up and +z south. The camera, objects and instances use them. X-Plane moves the origin from time to time as you fly, so convert from latitude, longitude and elevation (`world_to_local_coordinates`) when you need a place, rather than keeping local coordinates for long. See [Camera](./17_Camera.md#placing-the-camera-near-the-aircraft).

### Log.txt

X-Plane's log file, in the `X-Plane 12` folder. X-Plane and every plugin write to it, so start each of your lines with your plugin's name. It's the first place to look when a plugin doesn't load or doesn't work.

### Main thread

The thread X-Plane runs plugins on. X-Plane calls every entry point and callback there, one at a time, and the SDK's functions may only be called from it. See [Plugin State and Messages](./7_Plugin_State_and_Messages.md#where-the-plugin-struct-lives).

### Message

A notice X-Plane or another plugin sends a plugin, such as "an aircraft was loaded". It arrives in `plugin_receive_message`. See [Plugin State and Messages](./7_Plugin_State_and_Messages.md#messages-from-x-plane).

### Native paths

File paths in the operating system's own form, e.g. `/Users/pilot/X-Plane 12/` on macOS. Without them, X-Plane gives macOS plugins old-style `Macintosh HD:Users:pilot:X-Plane 12:` paths, which Rust's `std::fs` can't use. [`#[xplm_plugin]`](#attribute) turns native paths on.

### Object

A 3D model in X-Plane's OBJ file format: a cone, a sign, a hangar. A plugin loads one with `load_object` and shows it with [instances](#instance). See [3D Objects](./23_3D_Objects.md#loading-an-object).

### Orphaned dataref

A dataref whose plugin has unloaded. Handles to it still work, but it reads as `0` and can't be written, until a plugin creates it again.

### Panel Graphics

X-Plane's drawing API for plugin windows and instruments, new in X-Plane 12.4.4: shapes, lines, text and images, drawn in a draw callback. See [Windows](./9_Windows.md#drawing).

### Plugin

A dynamic library that X-Plane loads, with the file extension `.xpl`. It runs inside X-Plane, on X-Plane's main thread, and talks to X-Plane only through the [SDK](#sdk).

### Plugin Admin

X-Plane's window for plugins, under **Plugins → Plugin Admin**. It lists every loaded plugin by name, and lets the user enable or disable each one.

### Plugins folder

A folder named `plugins` that X-Plane loads plugins from. There's one in `X-Plane 12/Resources/` (loaded for every flight), and an aircraft or a scenery package can have its own (loaded only with that aircraft or scenery). Each plugin is a folder inside it, laid out as `<name>/<platform>/<name>.xpl`.

### Pop-out window

A plugin window moved out of X-Plane's window into a window of its own from the operating system, which the user can put on another monitor. See [Windows](./9_Windows.md#changing-the-window-windowref).

### SDK

X-Plane's Software Development Kit: the C functions X-Plane offers plugins, and the header files that describe them. Its functions start with `XPLM` (X-Plane Plugin Manager), e.g. `XPLMFindDataRef`. xplm-oxide wraps them in safe Rust. This book follows SDK version 4.4.0 (XPLM 4.4), which comes with X-Plane 12.4.4.

### SDK level

A version of the SDK, written XPLM 4.0, 4.1, … 4.4. Each X-Plane version supports a level, and each level adds functions. A plugin needs the X-Plane version of the newest function it calls. In xplm-oxide, the levels above 4.0 are [Cargo features](#cargo-feature) (`xplm410` … `xplm440`). See [X-Plane versions and Cargo features](https://github.com/inner-marker/xplm-oxide#x-plane-versions-and-cargo-features).

### Signature

A plugin's unique ID, such as `com.example.barebones`. Other plugins find yours by its signature. It's reverse-DNS style: your domain, backwards, then the plugin's name.

### Texel

A pixel of a texture: a picture X-Plane draws onto something, such as an [avionics device](#avionics-device)'s screen. X-Plane scales the picture to fit, so a texel may cover more or fewer pixels on your monitor. See [Screen and bezel](./13_Avionics_Devices.md#screen-and-bezel).

### Widget

One of X-Plane's own controls: a window, button, text field, check box, slider and so on, in X-Plane's widget style. Widgets form a tree, with a window at the root. See [Widgets](./12_Widgets.md).

## Rust terms

These are standard Rust. The [Rust Book](https://doc.rust-lang.org/book/) explains each one at length.

### Arc and atomics

Ways to share a value between [threads](#thread). `Arc` ("atomically reference-counted") gives several threads a handle to the same value; `Arc::clone` makes another handle, not a copy. Atomic types such as `AtomicBool` can be read and changed by several threads at once, safely. See [Background Threads](./24_Background_Threads.md#step-3-make-a-stop-flag).

### Attribute

The `#[...]` written above an item, such as `#[derive(Default)]`. `#[xplm_plugin(...)]` is an attribute macro: it reads the struct below it and writes more code, here the plugin's [entry points](#entry-point).

### Cargo feature

An optional part of a crate, turned on in `Cargo.toml`. xplm-oxide uses features for the [SDK levels](#sdk-level) (`xplm410` … `xplm440`, all on by default) and for Dear ImGui windows (`imgui`, off by default).

### cdylib

A Cargo crate type: a dynamic library with C-style functions, which programs written in other languages (such as X-Plane) can load. Every plugin crate has `crate-type = ["cdylib"]`.

### Channel

A one-way pipe between [threads](#thread), from `std::sync::mpsc`: one end sends values, the other receives them. A plugin's worker thread sends its results down a channel to the main thread. See [Background Threads](./24_Background_Threads.md#step-2-make-a-channel).

### Closure

A function written inline, such as `|phase| { ... }`, that can capture (borrow or own) values from around it. Some xplm-oxide functions take a closure as a [callback](#callback).

### Option and Result

`Option<T>` is a value that may be missing: `Some(value)` or `None`. `Result<T, E>` is the outcome of something that can fail: `Ok(value)` or `Err(error)`. Plugin struct fields are often `Option`s because they're filled in `plugin_start`, after the struct is built. Most xplm-oxide calls that ask X-Plane for something return a `Result`.

### Panic

Rust's way of stopping when something goes wrong that the code didn't handle, e.g. `unwrap()` on an `Err`. A panic that reached X-Plane would crash it, so xplm-oxide catches panics at every [entry point](#entry-point) and callback and logs them. Better still, don't panic: handle every `Result`.

### Prelude

A module that re-exports what you usually need, so one `use` brings it all in. Every sample in this book starts with `use xplm_oxide::prelude::*;`.

### Rc and Cell

Two standard library types that let several closures share one value on the same thread. `Rc<T>` (reference counted) is a pointer that can be cloned: every clone points to the same value, which lives until the last clone is dropped. `Cell<T>` lets you change a value through a shared reference (`get` and `set`); `RefCell<T>` does the same for values you borrow, such as a `Vec`. Neither can be sent to another thread: for that, see [Arc and atomics](#arc-and-atomics). See [Where the state lives](./14_Datarefs_Backed_by_Closures.md#where-the-state-lives).

### Thread

A line of code running alongside others. X-Plane calls plugins on its [main thread](#main-thread); a plugin can start threads of its own for slow work, but only the main thread may call the SDK. See [Background Threads](./24_Background_Threads.md).

### Trait

A set of methods that a type promises to have. The `Plugin` trait is the five methods X-Plane needs: `plugin_start`, `plugin_stop`, `plugin_enable`, `plugin_disable` and `plugin_receive_message`.

## xplm-oxide terms

### Callback

A function of yours that X-Plane calls, rather than your own code: a flight loop, a command handler, a menu click. You give it to X-Plane when you register it, and X-Plane calls it when the time comes.

### Handle

A value that stands for something in X-Plane, so your code can use it. X-Plane's handles are opaque: a number or pointer that means nothing to you, only to X-Plane. xplm-oxide wraps each one in a Rust type, such as `FlightLoop`, `DataRefDouble` or `CommandHandler`.

Many handles own what they stand for: while the handle exists, so does the thing in X-Plane, and dropping the handle removes it (a flight loop is destroyed, a dataref is unregistered, a command handler is unregistered). That's why handles are kept in fields of the [plugin struct](#plugin-struct). Some are only references, such as `Command`: dropping them changes nothing in X-Plane.

### Handler

A [callback](#callback) that runs when something happens. In this book, usually a command handler: a callback that X-Plane runs when a command runs.

### Immediate mode

A way of building a user interface where your code describes the whole window again every frame, and a widget's return value is its answer (a button returns `true` on the frame it's clicked). Dear ImGui works this way. See [Dear ImGui](./10_Dear_ImGui.md#immediate-mode).

### Plugin struct

Your struct marked with [`#[xplm_plugin]`](#attribute). It *is* your plugin: xplm-oxide builds it when X-Plane loads the plugin, calls its [`Plugin` trait](#trait) methods, and drops it after `plugin_stop`. Anything the plugin keeps while it runs is a field of it.

### Re-entrant call

A callback that X-Plane runs while your plugin is still inside another one: your code calls X-Plane, and X-Plane calls your plugin back before returning. The plugin struct is still in use further up the call stack, so [`with_state`](#with_state) gives `StateError::Busy`. The [Commands](./5_Commands.md#when-your-own-handler-doesnt-run) chapter has an example.

### with_state

The method [`#[xplm_plugin]`](#attribute) adds to your plugin struct, so callbacks can reach it: `MyPlugin::with_state(|plugin| ...)`. It gives the closure `&mut` the plugin struct, or a `StateError` if it can't. The `*_plugin_fn` and `*_plugin_handler` helpers, such as `FlightLoop::create_plugin_fn`, call it for you.
