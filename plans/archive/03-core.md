# 03: Core chapters (7 to 10) and the shipping appendix

**Status:** done (2026-12-14).

The Core group of [plan 02](../02-cover-the-rest-of-the-crate.md): chapters 7 to 10, and the appendix "Building, Installing and Shipping". Written one at a time, in this order, each reviewed and committed on its own. The first adds the "Core" part heading to `SUMMARY.md`.

Each chapter follows chapters 2 to 6: a whole plugin first (a copy of `checks/examples/chN_*.rs`), then a section per part of it, then the rest of the API in tables and short fragments (checked in `checks/examples/chN_fragments.rs`). Glossary links at first use; new terms are added to the glossary in the same step.

## 7: Plugin State and Messages (`7_Plugin_State_and_Messages.md`)

Chapters 3 and 5 introduced `with_state` and `Busy`. This chapter is the full account, and adds X-Plane's messages.

**Sample (`ch7_messages`):** a plugin that logs every message X-Plane sends it, decoded with `XPLMMessage::from_raw` (raw number for unknown ones), and keeps a count of aircraft loads in the plugin struct. Like the message handling in `ex15_planes`.

**Sections:**
- Where the plugin struct lives: a thread-local on X-Plane's main thread, so fields needn't be `Send` and need no `Mutex`; `NotLoaded` on any other thread.
- `with_state` in full: what it returns, when it's `Busy` or `NotLoaded`; calling it from your own closures (a fragment that handles both); what the `*_plugin_fn` and `*_plugin_handler` helpers do for you, and the other way to share state (`Rc<Cell<_>>` captured by closures, as `ex12` does).
- Panics: caught at every entry point and callback; what happens to the plugin when `plugin_start` panics (taken out, start fails) or a callback panics.
- X-Plane's messages: `PluginMessage`, `XPLM_PLUGIN_XPLANE`, the `XPLMMessage` table (what each means, which carry a plane index), `WeatherDelivered` needs `xplm430` (X-Plane 12.4.0).
- Messages that arrive while the plugin is busy: X-Plane's are delivered just after (example: "Reload this aircraft" from a menu); other plugins' are dropped with a log line; `DatarefsAdded` is dropped.
- Messages from other plugins: pointer to chapter 16.

**Limits:** SDK discrepancy 19 (undocumented message 116).

## 8: Menus (`8_Menus.md`)

**Sample (`ch8_menus`):** a submenu under **Plugins** with an action item (logs), a check-mark item whose state is a field of the plugin struct, a separator, an item that runs a command (`append_item_with_command`), and **Reload this plugin** (`reload_this_plugin`, `xplm440`, X-Plane 12.4.4). Like `ex7_menus`.

**Sections:** finding the Plugins menu (`get_plugin_menu_id`) and adding the parent item (`append_item_to`); `Menu::create_with_plugin_handler` and the handler's `Option<MenuItemIndex>`; keeping the item indexes; check marks and enabling items; separators and how indexes count them; command items (the handler isn't called for them); renaming and removing items; the aircraft menu (`get_aircraft_menu_id`); `create` and `create_with_handler`; dropping the `Menu`; `reload_this_plugin(for_replacement)`.

**Limits:** SDK discrepancy 11 (separators take an index; xplm-oxide's indexes match the handler's). Whether the parent item must be removed by hand: see "To check".

## 9: Windows (`9_Windows.md`)

**Sample (`ch9_windows`):** a small window showing the indicated airspeed, drawn with Panel Graphics (a background and one line of text); a **Shift+F8** hot key that shows and hides it; a click in the window that's consumed. Like parts of `ex21_windows` and `ex12_panel_graphics`.

**Sections:** `WindowOptions` and `Rect` (boxels, Y up); `WindowCallbacks` (draw is required; mouse, right click, wheel, cursor, key, touch); drawing just enough: `TransformScope::window_local`, a polygon and `Font::draw_string`, fonts made before the draw callback, the Panel Graphics chapter for the rest; reaching the plugin struct from window callbacks (no helper: `with_state`, or captured state; a `WindowRef` copy); `WindowRef` methods (visibility, geometry, title, keyboard focus, front); layers and decorations; pop-out and VR; gravity and resizing limits; screen size and monitors; hot keys (`KeyFlags::DOWN`), key sniffers; modifier keys (`get_modifier_keys`); dropping windows and hot keys (order, and never inside their own callbacks).

**Needs:** `xplm440` (X-Plane 12.4.4) for `Window`. Hot keys and key sniffers work on any X-Plane 12.

**Limits:** SDK discrepancies 9 (Command is reported as Control on macOS), 12 (no horizontal wheel on macOS; mouse events carry no modifiers), 13 (Panel Graphics origin), 20 (hot keys need `DOWN`). VR untested. Plugin hot keys aren't listed in X-Plane's keyboard settings. Tested on macOS only.

## 10: Dear ImGui (`10_Dear_ImGui.md`)

**Sample (`ch10_imgui`):** a Dear ImGui window with a button and click count, a text field with the focus ring, and a live sim value (a dataref moved into the closure). Like `ex11_imgui`.

**Sections:** the `imgui` feature (C++ compiler, X-Plane 12.4.4, use `xplm_oxide::imgui::dear_imgui`, the pinned version); `ImguiWindow::create` and `create_with`; `ImguiConfig` (fill the window, fonts, `xplane_font`, setup for style); the UI closure, called every frame (immediate mode); keyboard focus (`KeyboardFocus`, X-Plane's keys don't work while the window has it), `focus_ring`; Tab and keyboard navigation; state: captured in the closure, or a `WindowRef` copy for a menu; `frame_error`; when to use Dear ImGui and when widgets (pointer to chapter 12).

**Limits:** horizontal scrolling doesn't work on macOS (SDK discrepancy 12): drag the scrollbar.

**`checks/`:** the sample needs the `imgui` feature, which builds C++. Add a `checks` feature `imgui = ["xplm-oxide/imgui"]` and give `ch10_imgui` `required-features = ["imgui"]`; check with `cargo clippy --examples --all-features -- -D warnings`.

## Appendix: Building, Installing and Shipping (`Appendix_Building_and_Shipping.md`)

After the Glossary in `SUMMARY.md`, as a suffix chapter. Reference, not a tutorial; chapter 2's install sections link to it.

**Sections:** `cargo xplm-install` in full (installing it, the options table, how it finds X-Plane, the three scopes, the picker and recent targets, assets, `--universal`, `--out-dir`, what it prints, reinstalling while X-Plane runs); installing by hand; Cargo features and SDK levels (the table, targeting an older X-Plane, `MINIMUM_SDK`, `require_sdk_version`); checking what a built plugin needs (`scripts/check_xplane_version.py`, only in the library's repository); release builds; shipping a plugin (the `--out-dir` layout, what to put in the zip).

**Limits:** the tool isn't on crates.io and its name may change; tried in X-Plane on macOS only; Windows can't replace a loaded plugin; whether X-Plane on Windows accepts `/` in `xplane_relative_path` paths is unknown.

## To check while writing

- **Ch 8:** `remove_item_from`'s docs say destroying a submenu leaves its parent item in the Plugins menu, but `ex7` doesn't remove it in `plugin_stop`. Check in the source what the sample should do, and report it if `ex7` is wrong.
- **Ch 9:** the font file path (`Resources/fonts/DejaVuSans.ttf`, as `xplane_font` uses) and that drawing errors are reported once, not every frame.
- **Ch 10:** that `ch10_imgui` builds on this machine with the `imgui` feature (needs a C++ compiler).
- **Appendix:** "release builds": the library gives no advice for a plugin's `[profile.release]`. Say only what's documented, or leave it out.

## Library problems found while planning

To list in the summary, for xplm-oxide:

1. `Menu`'s doc example (`xplmwrap_menus.rs:134-137`) doesn't compile (`let` without `mut`, then reassigned).
2. `unsafe` blocks with no `// SAFETY:` comment in `xplmwrap_menus.rs` (lines 167, 303, 315, 445, 453, 465, 477, 515, 521, 657, 661, 671, 678, 707).
3. `ex7_menus`: `let _ = dr.set(…)` throws away the error; the module docs say "two items" for three, and name "Battery On" for "Battery On?"; typos; maybe doesn't remove its Plugins menu item (above).
4. `KeyFlags::CONTROL`'s docs (`xplmwrap_defs.rs:65`) say X-Plane uses Control rather than Command on macOS: the opposite of SDK discrepancy 9.
5. `keys.rs` (lines 5-6, 332) and `ex21` (lines 8-9) say hot keys can be remapped in X-Plane's keyboard settings; plan 27 found they aren't listed there.
6. `ex12` (lines 39, 42) says "pixels" for sizes in boxels.
7. The `imgui` module docs show `version = "0.1"` for the dependency (`src/imgui/mod.rs:14`); the crate isn't on crates.io.

## Progress

- [x] Plan approved (2026-12-14)
- [x] 7 Plugin State and Messages (2026-12-14): `ch7_messages`, `ch7_fragments`; "Core" part heading; glossary: Main thread, Message
- [x] 8 Menus (2026-12-14): `ch8_menus`, `ch8_fragments`; the sample removes its Plugins menu item in `plugin_stop`, as `remove_item_from`'s docs say (`ex7` doesn't)
- [x] 9 Windows (2026-12-14): `ch9_windows`, `ch9_fragments`; glossary: Boxel, Hot key, Key sniffer, Keyboard focus, Panel Graphics, Pop-out window
- [x] 10 Dear ImGui (2026-12-14): `ch10_imgui`, `ch10_fragments` (feature `imgui`, `required-features`; check with `--all-features`); glossary: Immediate mode; chapter 1's "more chapters" line updated
- [x] Appendix: Building, Installing and Shipping (2026-12-14): `appendix_fragments`; linked from chapter 2's install section. Release builds: only the library's own `[profile.release]` (stated as its workspace setting) and a warning against `panic = "abort"`, which stops xplm-oxide catching panics
