# Introduction

This book is a guide to writing plugins for the X-Plane flight simulator in Rust using the [`xplm-oxide`](https://github.com/inner-marker/xplm-oxide) crate.

## Who This Book Is For

You should know some Rust: how to create a project with Cargo, add a dependency, and build it. You should understand how structs, [traits](./Glossary.md#trait), [`Option` and `Result`](./Glossary.md#option-and-result) work.

You don't need to have written an X-Plane plugin before. The book explains X-Plane's side as it goes.

If you're new to Rust, start with these, then come back:

- [Rustlings](https://rustlings.rust-lang.org/): small exercises in reading and writing Rust.
- [The Rust Programming Language](https://doc.rust-lang.org/book/) ("the Rust Book"): the official introduction.
- [Rust by Example](https://doc.rust-lang.org/rust-by-example/): runnable examples of the language and its standard library.

If you know X-Plane plugins in C or C++ but not Rust, the same resources apply. Much of what you know carries over. You use the same [datarefs](./Glossary.md#dataref), [commands](./Glossary.md#command) and [flight loops](./Glossary.md#flight-loop), with Rust types around them.

## What Is a Plugin?

A [plugin](./Glossary.md#plugin) is a library that X-Plane loads and runs inside the simulator. Plugins read and change what's happening in the flight, add menus and windows, draw in the cockpit, and talk to other plugins. X-Plane offers them a C API, the X-Plane Plugin [SDK](./Glossary.md#sdk). `xplm-oxide` wraps that API in safe Rust, so you write ordinary Rust and the library deals with the C side.

## What `xplm-oxide` Gives You

- **Safe wrappers** for the SDK: datarefs, commands, flight loops, menus, windows, drawing, cockpit devices, the camera, navigation, aircraft, weather, sound, the map, 3D objects and more. Calls that can fail return a `Result`, and [handles](./Glossary.md#handle) clean up after themselves when they're dropped.
- **One attribute, `#[xplm_plugin]`,** that turns a Rust struct into a plugin, so you never write the C [entry points](./Glossary.md#entry-point) yourself.
- **Panic catching.** A [panic](./Glossary.md#panic) in your code is caught and logged, instead of crashing X-Plane. This doesn't prevent every crash. Other kinds of bugs can still crash X-Plane.
- **Logging** to X-Plane's [`Log.txt`](./Glossary.md#logtxt) and to a log file of the plugin's own.
- **Optional [Dear ImGui](https://github.com/ocornut/imgui) windows**, with the `imgui` Cargo [feature](./Glossary.md#cargo-feature). Dear ImGui gives your windows buttons, sliders, text fields and other controls.
- **Optional MP3, Ogg Vorbis and FLAC sounds**, with the `mp3`, `ogg` and `flac` features. Without them, a plugin plays WAV files and sounds made in code (see [Sound](./21_Sound.md#mp3-ogg-and-flac)).

`xplm-oxide` doesn't wrap everything in the SDK. Some old parts are left out on purpose. For example, it has no OpenGL drawing, so windows draw with [Panel Graphics](./Glossary.md#panel-graphics). Panel Graphics needs X-Plane 12.4.4 (XPLM 4.4, the `xplm440` feature, on by default). Every SDK function and whether it's wrapped is listed in [`PROGRESS.md`](https://github.com/inner-marker/xplm-oxide/blob/master/PROGRESS.md).

`xplm-oxide` is on [crates.io](https://crates.io/crates/xplm-oxide), and the [Barebones](./2_Barebones.md) chapter shows how to add it to a plugin. It's before version 1.0, so a breaking change raises the minor version (from 0.1 to 0.2), and any other change raises the patch version. Each release's changes are in the [CHANGELOG](https://github.com/inner-marker/xplm-oxide/blob/master/CHANGELOG.md).

## What You Need

- **Rust**, with edition 2024.
- **X-Plane 12.4.4 or newer**, to use everything. Most of the SDK works on older X-Plane 12 versions, and you can build a plugin for them by turning off the newer [SDK levels](./Glossary.md#sdk-level). Where the book uses something newer than X-Plane 12.04, it says which version it needs. The details are in [X-Plane versions and Cargo features](https://github.com/inner-marker/xplm-oxide#x-plane-versions-and-cargo-features).
- **macOS, Windows or Linux.** `xplm-oxide` builds and passes its tests on all three. So far it's been tested [in-sim](./Glossary.md#in-sim) mainly on macOS.
- **A C++ compiler**, only if you use the `imgui` feature. The feature builds Dear ImGui from source.

## How This Book Is Organized

Each chapter builds on the ones before it. The chapters are in these sections:

- Getting Started

  1. Introduction
  2. [Barebones](./2_Barebones.md)
  3. [Flight Loops](./3_Flight_Loops.md)
  4. [Datarefs](./4_Datarefs.md)
  5. [Commands](./5_Commands.md)
  6. [Utilities](./6_Utilities.md)

- Core

  7. [Plugin State and Messages](./7_Plugin_State_and_Messages.md)
  8. [Menus](./8_Menus.md)
  9. [Windows](./9_Windows.md)
  10. [Dear ImGui](./10_Dear_ImGui.md)

- Drawing and UI

  11. [Panel Graphics](./11_Panel_Graphics.md)
  12. [Widgets](./12_Widgets.md)
  13. [Avionics Devices](./13_Avionics_Devices.md)

- Between Plugins

  14. [Datarefs Backed by Closures](./14_Datarefs_Backed_by_Closures.md)
  15. [Shared Data](./15_Shared_Data.md)
  16. [Other Plugins](./16_Other_Plugins.md)

- The Simulation

  17. [Camera](./17_Camera.md)
  18. [Navigation](./18_Navigation.md)
  19. [Aircraft and Flights](./19_Aircraft_and_Flights.md)
  20. [Weather](./20_Weather.md)
  21. [Sound](./21_Sound.md)
  22. [Map](./22_Map.md)
  23. [3D Objects](./23_3D_Objects.md)

- Additional Topics

  24. [Background Threads](./24_Background_Threads.md)

- Appendices

  - [Glossary](./Glossary.md)
  - [Building, Installing and Shipping](./Appendix_Building_and_Shipping.md)

## About the Code Samples

- **Every whole plugin in the book compiles against `xplm-oxide` as it is now.** When the book is published, each full-plugin code sample is compiled against the listed `xplm-oxide` crate version.
- **The samples follow the rules for a plugin you'd ship.** They don't use `unwrap`, `expect` or anything else that panics. They log errors and carry on, and they give magic numbers names.
- **Each chapter names the library example to look at.** The library's [`examples/`](https://github.com/inner-marker/xplm-oxide/tree/master/examples) folder has a complete, working plugin for each main part of the SDK, from `ex1_bare_bones` to `ex22_avionics`.

## Where Else to Look

- **The [`xplm-oxide` repository](https://github.com/inner-marker/xplm-oxide)** on GitHub, for the library's source and README.
- **The [API reference](https://docs.rs/xplm-oxide)** on docs.rs. It covers every feature, including `imgui`.
- **The [library's examples](https://github.com/inner-marker/xplm-oxide/tree/master/examples).**
- **[SDK discrepancies](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md)**, the places where X-Plane does something different from what the SDK's headers say. They were found while building `xplm-oxide`. The book links to them where they matter.
- **X-Plane's [SDK documentation](https://developer.x-plane.com/sdk/)**, for what each SDK function does. Check which SDK version a page describes. This book follows SDK 4.4.0, the final release (4.4.0-r2), not the earlier beta.
- **This book's [repository](https://github.com/inner-marker/xplm-oxide-book)** on GitHub, if you find a mistake in the book.
