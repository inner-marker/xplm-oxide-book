# 01: Bring the book up to date with xplm-oxide

**Status:** done 2026-12-14 (approved 2026-12-14): Phase A, then Phase B (plan 02).

The library's TODO item "Update and extend the XPLM Oxide Book" (`../xplm-oxide/docs/TODO.md`) asks for this plan, written after a look at what the book already has.

## What the book has now

The book was last written in May 2026. xplm-oxide's public history starts on 2026-11-30 and has had 30 plans since then. Every chapter was written against the older API.

| Chapter | State |
| --- | --- |
| 1 Introduction | Mostly fine. Has typos. Doesn't say what xplm-oxide covers, which X-Plane versions it needs, or what the Cargo features do. |
| 2 Barebones | Out of date. It uses `use xplm_oxide::*` and says there's no prelude (there is now: `xplm_oxide::prelude`). It uses a bare `#[xplm_plugin]` with `x_plugin_start!`, which was removed by plan 22. Now it's `#[xplm_plugin(name, signature, description, new)]`. Installing is done by hand; the library now has `cargo xplm-install` (plan 25, not yet published). |
| 3 Flight Loops | Out of date. Uses `x_plugin_start!`, `.expect()`, and a `plugin_state` argument. The schedule methods need checking against `xplmwrap_processing.rs`. |
| 4 Datarefs | Out of date (same macro and error handling). Doesn't cover `PublishedDataRef` (closure datarefs, plan 21). |
| 5 Commands | Out of date (same). Has typos (`Command::crerate`). |
| 6 Utilities | Out of date. `FilePathUtilities::get_prefrences_path` is now `get_prefs_path`; the methods take `&self`. Doesn't cover `plugin_folder` or `xplane_relative_path` (plan 25). "Error Callbacks" is an empty heading. |
| Appendices 1, 2 | Headings only. `Appendix_1_xplm_sys.md` is a stray file that isn't in `SUMMARY.md`. |

**The published book is broken.** `SUMMARY.md` links `4_Datarefs.md` and `5_Commands.md`, but the files are `4_datarefs.md` and `5_commands.md`. On macOS this builds. GitHub's runner is Linux, where mdBook creates the missing files, which are empty. So the Datarefs and Commands chapters are probably empty on the website.

The library covers much more than the book now: menus, windows, Dear ImGui, widgets, Panel Graphics, avionics, camera, navigation, planes and flight descriptions, weather, sound, map, instances and scenery, shared data and plugin messages, and the install tool.

## The work, in two phases

**Phase A: fix what's there.** Fix the file name case. Bring chapters 1 to 6 up to date with the API, with samples that compile, follow AGENTS.md's sample rules, and match an example (`ex1` to `ex8`, `ex20`). Add the known limits each chapter touches. One chunk per chapter, so you can review and commit each one.

**Phase B: add chapters.** One chunk per chapter, in an order you choose (decision 2). Each one needs its own short plan before it's written, and a change to `SUMMARY.md` (which needs your approval).

## Decisions (made 2026-12-14)

1. **File names:** rename the files to `4_Datarefs.md` and `5_Commands.md` (the user runs `git mv`).
2. **Phase B covers everything**, in this order:
   1. Core: plugin state and callbacks (`with_state`, re-entrant calls), menus, windows, Dear ImGui, installing and Cargo features.
   2. Drawing and UI: Panel Graphics, widgets, avionics devices.
   3. Inter-plugin: shared data, plugin messages, closure datarefs (`PublishedDataRef`).
   4. Simulation: camera, navigation, planes and flight descriptions, weather, sound, map, instances and scenery.
3. **Installing:** show both. First the folder layout by hand, then `cargo xplm-install`, with a note that it isn't published yet.
4. **Sample checks:** a check crate in this repository, `checks/`, with a path dependency on `../xplm-oxide`. Each whole-plugin sample is its own example target (`checks/examples/ch2_barebones.rs`, …), because `#[xplm_plugin]` generates X-Plane's entry points and two plugins can't share one library. It builds into its own `checks/target/` (git-ignored), never into `../xplm-oxide`. Each sample in the book is a copy of the code in `checks/`; a fragment marked `ignore` says why.
5. **Appendices:** remove them for now (from `SUMMARY.md`, and delete the three files).
6. **Glossary** (asked for 2026-12-14): `src/Glossary.md`, last in `SUMMARY.md`, one heading per term (X-Plane, Rust and xplm-oxide terms). Each chapter links a term to it the first time the chapter uses it. Chapters 2 to 5 were linked before chapter 6 was written.

## Checks for each chunk

The "Before saying a task is done" list in AGENTS.md.

## Progress

- [x] Decisions 1 to 6
- [x] Glossary written; chapters 2 to 5 linked (2026-12-14)
- [x] A: file names, appendices removed, `checks/` crate set up (2026-12-14). `checks/` lints AGENTS.md's sample rules (no panics, no `as`, SAFETY comments, no stdout); `cargo clippy --examples -- -D warnings` there checks every sample.
- [x] A: chapters 1 to 6, one chunk each
  - [x] 2 Barebones (2026-12-14): sample is `checks/examples/ch2_barebones.rs`; install by hand and with `cargo xplm-install`
  - [x] 3 Flight Loops (2026-12-14): sample is `checks/examples/ch3_flight_loop.rs`; the `ignore` fragments not in it are checked in `ch3_fragments.rs`
  - [x] 4 Datarefs (2026-12-14): sample is `checks/examples/ch4_datarefs.rs`, fragments in `ch4_fragments.rs`; `PublishedDataRef` only pointed to (its own chapter in Phase B)
  - [x] 5 Commands (2026-12-14): sample is `checks/examples/ch5_commands.rs`, fragments in `ch5_fragments.rs`; covers the re-entrant `Busy` case
  - [x] 6 Utilities (2026-12-14): sample is `checks/examples/ch6_utilities.rs`, fragments in `ch6_fragments.rs`; adds `plugin_folder`, `xplane_relative_path`, `require_sdk_version`
  - [x] 1 Introduction (2026-12-14): who it's for, what xplm-oxide covers and leaves out, requirements, the chapters, the glossary, how samples are checked
- [x] B (2026-12-14): planned in [02-cover-the-rest-of-the-crate.md](02-cover-the-rest-of-the-crate.md)
