# Introduction

This book is a guide to writing plugins for the X-Plane 12 flight simulator in Rust, with [xplm-oxide](https://github.com/inner-marker/xplm-oxide).

A [plugin](./Glossary.md#plugin) is a library that X-Plane loads and runs inside the simulator. Plugins read and change what's happening in the flight, add menus and windows, draw in the cockpit, and talk to other plugins. X-Plane offers them a C API, the X-Plane Plugin [SDK](./Glossary.md#sdk). xplm-oxide wraps that API in safe Rust, so you write ordinary Rust and the library deals with the C side.

## Who this book is for

You should know some Rust: how to create a project with Cargo, add a dependency, and build it, and how structs, [traits](./Glossary.md#trait), [`Option` and `Result`](./Glossary.md#option-and-result) work. You don't need to have written an X-Plane plugin before. The book explains X-Plane's side as it goes.

If you're new to Rust, start with these, then come back:

- [The Rust Programming Language](https://doc.rust-lang.org/book/) ("the Rust Book"): the official introduction.
- [Rustlings](https://rustlings.rust-lang.org/): small exercises in reading and writing Rust.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): runnable examples of the language and its standard library.

If you know X-Plane plugins in C or C++ but not Rust, the same resources apply. Much of what you know carries over: the same [datarefs](./Glossary.md#dataref), [commands](./Glossary.md#command) and [flight loops](./Glossary.md#flight-loop), with Rust types around them.

## What xplm-oxide gives you

- **Safe wrappers** for the SDK: datarefs, commands, flight loops, menus, windows, drawing, cockpit devices, the camera, navigation, aircraft, weather, sound, the map, 3D objects and more. Calls that can fail return a `Result`, and [handles](./Glossary.md#handle) clean up after themselves when they're dropped.
- **One attribute, `#[xplm_plugin]`,** that turns a Rust struct into a plugin, so you never write the C [entry points](./Glossary.md#entry-point) yourself.
- **No crashes from Rust panics:** a [panic](./Glossary.md#panic) in your code is caught and logged, instead of crashing X-Plane.
- **Logging** to X-Plane's [`Log.txt`](./Glossary.md#logtxt) and to a log file of the plugin's own.
- **Optional [Dear ImGui](https://github.com/ocornut/imgui) windows**, with the `imgui` Cargo [feature](./Glossary.md#cargo-feature).

It doesn't wrap everything in the SDK. Some old parts are left out on purpose: for example, it has no OpenGL drawing, so windows draw with Panel Graphics, new in X-Plane 12.4.4. Every SDK function and whether it's wrapped is listed in [`PROGRESS.md`](https://github.com/inner-marker/xplm-oxide/blob/master/PROGRESS.md).

xplm-oxide is before version 1.0, and isn't on crates.io yet: you use it from its git repository (the [Barebones](./2_Barebones.md) chapter shows how). Its API may still change between versions.

## What you need

- **Rust**, with edition 2024.
- **X-Plane 12.4.4 or newer**, to use everything. Most of the SDK works on older X-Plane 12 versions, and a plugin can be built for them by turning off the newer [SDK levels](./Glossary.md#sdk-level). Where the book uses something newer than X-Plane 12.04, it says which version it needs. The details are in [X-Plane versions and Cargo features](https://github.com/inner-marker/xplm-oxide#x-plane-versions-and-cargo-features).
- **macOS, Windows or Linux.** xplm-oxide builds and passes its tests on all three, but so far it's been tried inside X-Plane mainly on macOS.
- **A C++ compiler**, only if you use the `imgui` feature: it builds Dear ImGui from source.

## How this book is organised

Each chapter builds on the ones before it:

1. **[Barebones](./2_Barebones.md):** the smallest plugin, and how to build and install it.
2. **[Flight Loops](./3_Flight_Loops.md):** running code during X-Plane's frames, and how [callbacks](./Glossary.md#callback) reach your plugin.
3. **[Datarefs](./4_Datarefs.md):** reading and writing X-Plane's values, and creating your own.
4. **[Commands](./5_Commands.md):** handling and running X-Plane's actions, and creating your own.
5. **[Utilities](./6_Utilities.md):** folders, versions, situations and other small tools.

More chapters are on the way: menus, windows, Dear ImGui, drawing, cockpit devices, sharing data between plugins, and the rest of the SDK.

The words this book uses in a particular sense, from X-Plane, Rust or xplm-oxide, are explained in the [Glossary](./Glossary.md). Each chapter links a term there the first time it uses it.

## About the code samples

- **Every whole plugin in the book compiles against xplm-oxide as it is now.** Each one is checked by building it. Shorter pieces of code are parts of those plugins, or are checked the same way.
- **The samples follow the rules for a plugin you'd ship:** no `unwrap`, `expect` or other panics; errors are logged and the plugin carries on; magic numbers have names.
- **Each chapter names the library example to look at.** The library's [`examples/`](https://github.com/inner-marker/xplm-oxide/tree/master/examples) folder has a complete, working plugin for each main part of the SDK, from `ex1_bare_bones` to `ex22_avionics`.

## Where else to look

- **The API documentation.** Run `cargo doc --open` in your plugin's folder, and find `xplm_oxide` in the list.
- **The [library's examples](https://github.com/inner-marker/xplm-oxide/tree/master/examples).**
- **[SDK discrepancies](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md):** the places where X-Plane does something different from what the SDK's headers say, found while building xplm-oxide. The book links to them where they matter.
- **X-Plane's [SDK documentation](https://developer.x-plane.com/sdk/)**, for what each SDK function does. Check which SDK version a page describes: this book follows SDK 4.4.0.
