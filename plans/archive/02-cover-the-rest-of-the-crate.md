# 02: Cover the rest of xplm-oxide

**Status:** done 2026-12-14 (approved 2026-12-14): Core (plan 03), Drawing and UI (plan 05), Between Plugins (plan 06) and The Simulation (plan 07).

Phase B of [plan 01](01-update-to-current-api.md): chapters for everything in xplm-oxide that chapters 1 to 6 don't cover. Plan 01 decided the groups and their order (decision 2). This plan proposes the chapters, what each one covers, and how they're written.

## What's left to cover

From `../xplm-oxide/src/wrappers/`, `src/imgui/`, `PROGRESS.md` and the examples:

| Module or area | Example | SDK level |
| --- | --- | --- |
| Plugin state, `with_state`, panics, X-Plane's messages | (all) | 4.0 |
| `xplmwrap_menus` | `ex7_menus` | 4.0 (`reload_this_plugin` 4.4) |
| `xplmwrap_display`: windows, pop-out, VR, key sniffers, hot keys, monitors | `ex21_windows` | 4.4 (`Window` draws with Panel Graphics) |
| `imgui` | `ex11_imgui`, `ex0_testbench` | 4.4 and the `imgui` feature |
| `cargo-xplm-install`, Cargo features, `MINIMUM_SDK`, shipping | (all) | n/a |
| `xplmwrap_panel_graphics` | `ex12_panel_graphics` | 4.4 |
| `xplmwrap_widgets`, `_standard_widgets`, `_widget_defs`, `_widget_utils` | `ex19_widgets` | 4.0 (`WindowRef` 4.4) |
| `xplmwrap_display::avionics` | `ex22_avionics` | 4.4 |
| `SharedData` (`xplmwrap_data_access`) | `ex14_shared_data` | 4.0 |
| `xplmwrap_plugin`: finding other plugins, messages, features, reloading | `ex14_shared_data` | 4.0 (`reload_this_plugin` 4.4) |
| `PublishedDataRef` | `ex20_closure_datarefs` | 4.0 |
| `xplmwrap_camera` | `ex9_camera_control` | 4.0 |
| `xplmwrap_navigation` | `ex10_navigation` | 4.0 (FMS flight plans 4.1) |
| `xplmwrap_planes`, flight descriptions | `ex15_planes` | 4.0 (flights 4.3) |
| `xplmwrap_weather` | `ex16_weather` | 4.0 to read (setting 4.2) |
| `xplmwrap_sound` | `ex17_jumping_giant` | 4.2 |
| `xplmwrap_map` | `ex18_map_trail` | 4.0 |
| `xplmwrap_instance`, `xplmwrap_scenery`, `xplmwrap_graphics` (coordinates) | `ex13_instances`, `ex17_jumping_giant` | 4.0 (more in 4.2 and 4.4) |

Not wrapped by the library, so not covered: browser (CEF) content, XPUIGraphics, OpenGL drawing, the deprecated APIs. Chapter 1 already says so.

## Proposed chapters

Numbering continues from chapter 6 (chapters 7 to 23), in plan 01's group order. Each chapter has a whole plugin in `checks/` (like chapters 2 to 6), names its library example, says which X-Plane version it needs, and links the SDK discrepancies it touches.

### Core

| # | Chapter | Covers | Known limits to state |
| --- | --- | --- | --- |
| 7 | Plugin State and Messages | How the plugin struct is stored; `with_state` and `StateError` in full; what the `*_plugin_fn` helpers do; main thread only; panics; X-Plane's messages (`XPLMMessage`), and messages that arrive while the plugin is busy. | Discrepancy 19 (message 116). |
| 8 | Menus | `Menu`, items, separators, check marks, command items, the Plugins menu, `reload_this_plugin`. | Discrepancy 11 (separators take an index). |
| 9 | Windows | `Window`: create, show, position, decorations, layers; drawing a little with Panel Graphics (enough for the window); mouse, wheel and keys; pop-out and VR; gravity and resizing limits; monitors; key sniffers and hot keys. | Discrepancies 9 (Control is Command on macOS), 12 (no horizontal wheel), 13 (Panel Graphics origin), 20 (hot keys need `DOWN`). VR untested. |
| 10 | Dear ImGui | The `imgui` feature, `ImguiWindow`, fonts, style, keyboard focus. | Horizontal scrolling doesn't work on macOS (discrepancy 12); drag the scrollbar. Needs a C++ compiler. |

### Appendix

| Appendix | Covers | Known limits to state |
| --- | --- | --- |
| Building, Installing and Shipping (`Appendix_Building_and_Shipping.md`) | `cargo xplm-install` in full (scopes, picker, assets, `--universal`, `--out-dir`); Cargo features and SDK levels; `MINIMUM_SDK`; `check_xplane_version.py`; release builds. Written with the Core group; reference, not part of the reading order. | Tool not on crates.io; tried on macOS only. |

### Drawing and UI

| # | Chapter | Covers | Known limits to state |
| --- | --- | --- | --- |
| 11 | Panel Graphics | Shapes, lines, text and fonts, images (texture atlas), transforms, scissors and masks, touch zones, retained drawing; legacy text from `xplmwrap_graphics`. | Discrepancies 1 (draw call coordinates), 13. |
| 12 | Widgets | X-Plane's own widgets: windows, buttons, text fields, check boxes, sliders, progress bars; messages and events; layout. When to use widgets, and when Dear ImGui. | Discrepancy 16 (fixed layout keeps the bottom left). |
| 13 | Avionics Devices | Customising X-Plane's devices (drawing over the G1000), creating your own device, bezels, touch, binding to a 3D object, pop-out and VR. | VR untested. |

### Between plugins

| # | Chapter | Covers | Known limits to state |
| --- | --- | --- | --- |
| 14 | Datarefs Backed by Closures | `PublishedDataRef`: computed values, checked writes, read-only datarefs, several types, arrays and strings; cost. | |
| 15 | Shared Data | `SharedData`: sharing a value, change notifications. | Discrepancies 3, 4, 5. |
| 16 | Other Plugins | Finding plugins, their info, enabling and disabling them, sending messages, SDK features, reloading plugins. | Discrepancies 6, 7, 10. |

### The simulation

| # | Chapter | Covers | Known limits to state |
| --- | --- | --- | --- |
| 17 | Camera | Taking and releasing the camera, placing it each frame. | |
| 18 | Navigation | Navaid searches, the FMS and flight plans. | Discrepancy 17 (search during start-up). |
| 19 | Aircraft and Flights | The user's aircraft, AI aircraft (acquire, load, disable AI), starting a flight from a description. | Discrepancies 15, 18, 21. |
| 20 | Weather | Reading the weather and METARs; setting and erasing it (experimental). | Discrepancy 14. |
| 21 | Sound | `PcmSound`, 3D position, fades; WAV only for now. | |
| 22 | Map | Map layers, icons and labels. | Discrepancy 8. |
| 23 | 3D Objects | Loading objects, instances, per-instance datarefs, coordinate spaces, terrain probes, magnetic variation, local and world coordinates. | |

## Decisions (made 2026-12-14)

1. **Chapters:** the 17 above, one per topic, plus the appendix.
2. **Part headings in `SUMMARY.md`:** "Getting Started" (1 to 6), "Core", "Drawing and UI", "Between Plugins", "The Simulation". The Glossary and the appendix stay after them, as suffix chapters. A part heading is added when its first chapter is.
3. **Building, Installing and Shipping:** an appendix, written with the Core group.
4. **Planning:** one plan per group (`03-core.md`, …), listing each chapter's sample and sections. You approve a group, then the chapters are written one at a time, each reviewed and committed on its own.

## To check before writing

- Part headings: checked. mdBook 0.4.36's guide (`guide/src/format/summary.md` at tag `v0.4.36`) documents part titles (`# My Part Title`).
- The chapter numbers and file names (`7_Plugin_State_and_Messages.md`, …, `Appendix_Building_and_Shipping.md`) are final once the chapters exist: renaming one later breaks links.

## Progress

- [x] Decisions 1 to 4
- [x] "Getting Started" part heading (2026-12-14)
- [x] Core ([plan 03](03-core.md)), with the appendix (2026-12-14)
- [x] Drawing and UI ([plan 05](05-drawing-and-ui.md), 2026-12-14)
- [x] Between plugins ([plan 06](06-between-plugins.md), 2026-12-14)
- [x] The simulation ([plan 07](07-the-simulation.md), 2026-12-14)
- [x] "Additional Topics" part: Background Threads ([plan 04](04-background-threads.md), 2026-12-14)
