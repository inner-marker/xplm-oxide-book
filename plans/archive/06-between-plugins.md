# 06: Between Plugins chapters (14 to 16)

**Status:** approved 2026-12-14; done 2026-12-14.

The Between Plugins group of [plan 02](../02-cover-the-rest-of-the-crate.md): chapters 14 Datarefs Backed by Closures, 15 Shared Data and 16 Other Plugins. Written one at a time, in this order, each reviewed and committed on its own. The first adds the "Between Plugins" part heading to `SUMMARY.md`, after Drawing and UI and before Additional Topics.

Each chapter follows chapters 7 to 13: a whole plugin first (a copy of `checks/examples/chN_*.rs`), then a section per part of it, then the rest of the API in tables and short fragments (checked in `checks/examples/chN_fragments.rs`). Glossary links at first use; new terms are added to the glossary in the same step.

Everything in this group works on any X-Plane 12 (XPLM 4.0), except `reload_this_plugin` (X-Plane 12.4.4, `xplm440`), which chapter 8 already covers.

## Decisions (2026-12-14)

1. **Chapter 15 has two small plugins** that share the same data: one writes it, the other is told when it changes. Both are whole programs in `checks/`.
2. **Chapter 16's sample sends messages to itself.** Its menu handler is a closure (`Menu::create_with_handler`) that doesn't hold the plugin struct, so the message reaches `plugin_receive_message`. The chapter explains why sending from a handler that holds the struct (`create_with_plugin_handler`) drops the message instead.
3. **Lending data with a message** is a compiled fragment in chapter 16: the sender lends an `i32`, the receiver casts it back in an `unsafe` block with a `// SAFETY:` comment.

## 14: Datarefs Backed by Closures (`14_Datarefs_Backed_by_Closures.md`)

Chapter 4 made datarefs that store a value. This chapter is `PublishedDataRef`, whose reads and writes run Rust code.

**Sample (`ch14_published_datarefs`):** three datarefs under `example/ch14/`:

- `airspeed_kt`, read-only, float **and** double: the sim's true airspeed in m/s, converted to knots on every read.
- `brightness`, writable float, kept in the plugin struct (`read_float_plugin_fn` / `write_float_plugin_fn`): writes are clamped to 0 to 1 and logged.
- `status`, read-only bytes: "climbing", "descending" or "level", worked out by a flight loop once a second and only copied by the read closure.

Like `ex20_closure_datarefs`, smaller. Watch and edit them with DataRefTool.

**Sections:** value-backed or published (a table); naming (`sim/` is X-Plane's); the builder (`PublishedDataRef::builder`, `read_*`, `write_*`, `register`, `PublishError`); read-only (no write closure); several types for one dataref; arrays and bytes (`read_float_array` fills a `Vec`, `write_float_array` gets an offset and a slice); state in an `Rc<Cell<_>>` or in the plugin struct (`*_plugin_fn`), and which to choose; **when closures run** (anyone's read, at any time, maybe many times a frame) and **keeping reads cheap** (the measured costs in the docs; do the work in a flight loop); when a closure can't run (reading its own dataref, the plugin struct busy, a panic: the last value is returned, the first case is logged); dropping unregisters (not inside its own closure); main thread only. Chapter 4's "A later chapter covers it" becomes a link here.

**Limits:** none in `sdk-discrepancies.md`. A `*_plugin_fn` closure can't run when the plugin reads its own dataref from its own callback (`StateError::Busy`); the chapter says how to avoid it.

## 15: Shared Data (`15_Shared_Data.md`)

**Samples (decision 1):** two plugins that share the int `example/shared/counter`. Like `ex14_shared_data`, split in two.

- **`ch15_counter_writer`:** shares the counter without a callback. A Plugins menu item, **Increment the shared counter**, adds 1.
- **`ch15_counter_watcher`:** shares the same counter with a change callback (`share_plugin_fn`) that logs the new value. It writes nothing, so its callback never finds its own plugin busy.

Installed together, each click in the writer's menu shows up in `Log.txt` from the watcher. Either can be loaded first: whichever shares the name first makes X-Plane create it.

**Sections:** what shared data is (no owner; X-Plane creates it when the first plugin shares it; it stays after everyone unshares); sharing (`SharedData::share`, `share_with_callback`, `share_plugin_fn`; `ShareError`; plugins must agree on the type); reading and writing through the ordinary dataref handles (`DataRefInt::find(shared.name())`); change callbacks: run inside the write, and for the plugin's own writes too (discrepancy 4), so `share_plugin_fn` is skipped when the plugin writes from its own callback; arrays start with one element and grow (discrepancy 5); dropping unshares (discrepancy 3: the library handles the odd result); which to use: stored dataref, published dataref, shared data or messages (a table).

**Limits:** SDK discrepancies 3, 4 and 5.

## 16: Other Plugins (`16_Other_Plugins.md`)

**Sample (`ch16_other_plugins`):** a Plugins menu (a closure handler, decision 2) with:

- **List plugins:** logs every plugin's name, signature, path and whether it's enabled (`count_plugins`, `get_plugin_by_index`, `get_plugin_info`, `is_plugin_enabled`).
- **Send a message to myself:** finds the plugin's own ID (`get_plugin_id`, or `find_plugin_by_signature` with its own signature), sends an agreed message number with no data, and `plugin_receive_message` logs it with the sender's ID (`msg.from`).

**Sections:** plugin IDs and finding plugins (by signature, by path, by index; `XPLM_NO_PLUGIN_ID`; `get_plugin_id` for yourself); plugin info (`get_plugin_info`, `PluginInfo`; asking for yourself during `plugin_start` gives empty fields, discrepancy 7, which says to ask for the path only; whether `plugin_folder` works then is in "To check"); enabling and disabling other plugins (`enable_plugin`, `disable_plugin`); messages: numbers above `0x00FF_FFFF` (below is X-Plane's), agreeing on them, broadcasting with `XPLM_NO_PLUGIN_ID`, delivery is synchronous (discrepancy 10), sending to yourself from your own callback is dropped as busy, `plugin_receive_message` and `msg.from` (chapter 7 covers X-Plane's messages); lending data (decision 3; fragment); SDK features (`XPLMFeature`, `is_supported`, `is_enabled`, `set_enabled`, `enumerate_features`; native paths on by default, native widget windows in chapter 12); reloading all plugins (`reload_all_plugins` shows a dialog first, discrepancy 6; `reload_this_plugin` is in chapter 8).

**Limits:** SDK discrepancies 6, 7 and 10.

## To check while writing

- **Ch 14:** how often `airspeed_kt` is read while DataRefTool watches it (`ex20` logs a read count); not needed for the sample, but the chapter shouldn't guess.
- **Ch 15:** that the watcher's callback fires for the writer's writes (discrepancy 4 says every sharer is notified, synchronously); `ex14` and the test bench check this between two plugins.
- **Ch 16:** that a closure menu handler (`create_with_handler`) doesn't hold the plugin struct, so the message isn't dropped (read from the source; not tried in-sim). Whether `get_plugin_info` fills in the path during `plugin_start` (discrepancy 7 says it's logged by `ex17` but not recorded); if unknown, the chapter says so.

## Library problems found while planning

To list in the summary, for xplm-oxide:

1. `enable_plugin` reports a plugin that refused to enable as `PluginError::PluginInfoUnavailable`, a name that says something else.
2. Typo in `enable_plugin`'s docs: "retuned".
3. `XPLMFeature`'s docs point to the developer website, which may describe another SDK version, and `is_enabled` / `set_enabled` return `Result<_, &'static str>` rather than an error type.
4. `PluginError` doesn't implement `Display` (or `std::error::Error`), unlike the crate's other error types, so `{err}` doesn't compile.
5. `get_plugin_info`'s docs name a `PluginInfoError` type that doesn't exist (it's `PluginError`).
6. `reload_this_plugin`'s docs say "Requires X-Plane 12.4.4" twice. `enumerate_features`'s note ("should only be called in `plugin_start()`, `plugin_enable()`, or only one time") doesn't say why.
7. `SharedData`'s docs say the data stays after every plugin has unshared it; `ex14_shared_data`'s `plugin_stop` comment says it stays "while any other plugin still shares it".

## Progress

- [x] Plan approved (2026-12-14)
- [x] 14 Datarefs Backed by Closures, and the "Between Plugins" part heading (2026-12-14): `ch14_published_datarefs`, `ch14_fragments`; glossary: Rc and Cell; chapter 4's forward reference now links here. `airspeed_kt` is float and double, not int and float as planned: rounding a float to an int needs `as`, which the sample rules forbid. The read count while DataRefTool watches isn't given (not measured)
- [x] 15 Shared Data (2026-12-14): `ch15_counter_writer`, `ch15_counter_watcher`, `ch15_fragments`. The watcher uses `share_plugin_fn`, not `share_with_callback` as planned: it never writes the counter, so its plugin struct is always free, and the chapter can show why the writer couldn't do the same (`share_with_callback` is a fragment). Not run in-sim
- [x] 16 Other Plugins (2026-12-14): `ch16_other_plugins` (finds itself by signature rather than only `get_plugin_id`, to show the usual lookup), `ch16_fragments` (lending data with its `// SAFETY:` comment, broadcast, by path, enable and disable, features, reload all). Chapter 7's and chapter 15's forward references now link here. `PluginError` has no `Display`, so the samples log it with `{err:?}`. Plugin IDs: the chapter follows `XPLMDefs.h` (an ID can change when a plugin is reloaded). `plugin_folder` in `plugin_start`: the library's docs say it was checked in-sim (its plan 25). Not run in-sim
