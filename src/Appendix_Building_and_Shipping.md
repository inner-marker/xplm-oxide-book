# Appendix: Building, Installing and Shipping

This appendix is a reference, not a tutorial. It shows how to build a plugin, install it into X-Plane, choose which X-Plane versions it runs on, and package it for other people. [Barebones](./2_Barebones.md#build-and-install) covers the short version.

## Building

A plugin is a Rust library that Cargo builds as a [`cdylib`](./Glossary.md#cdylib), which is a `.dylib` on macOS, a `.dll` on Windows and a `.so` on Linux. X-Plane loads it as a `.xpl` file.

| Build | Command | Use it for |
| --- | --- | --- |
| Debug | `cargo build` | Day-to-day work. Builds faster, but the plugin runs slower. |
| Release | `cargo build --release` | Measuring speed, and anything you give to other people. |

The difference can be large. In the [Background Threads](./24_Background_Threads.md#why-a-thread) chapter, the same search took about half a second in a release build and almost 4 seconds in a debug build.

**Each computer builds for itself.** A Mac builds the macOS plugin, Windows the Windows one, and Linux the Linux one. To ship for all three, build on all three (see [Shipping](#shipping-a-plugin)).

<div class="warning">

With `panic = "abort"` in a `Cargo.toml` profile, any [panic](./Glossary.md#panic) in your plugin closes X-Plane. Leave it out. `xplm-oxide` catches panics before they reach X-Plane and logs them, but `abort` stops Rust from catching them.

</div>

`xplm-oxide`'s own examples are built with `opt-level = 3`, `lto = "fat"`, `strip = "symbols"` and `overflow-checks = true` in `[profile.release]`. Those are the library's settings for its own workspace, not something your plugin needs. Cargo's defaults work.

## Installing with `cargo xplm install`

`cargo xplm install` builds a plugin and copies it into X-Plane, in the right layout. Install the command once:

```sh
cargo install cargo-xplm
```

Cargo puts it in `~/.cargo/bin`, and runs it as `cargo xplm`. To update it, run the same command again. To remove it, run `cargo uninstall cargo-xplm`. `cargo xplm` on its own lists its subcommands (so far only `install`); it never installs anything.

So far it's been tried with X-Plane on macOS only. On Windows and Linux it builds and lays out plugins in the library's automated builds (CI), but hasn't been tried with X-Plane.

### Using It

Run it in your plugin's folder:

```sh
cargo xplm install                                                # debug build; asks where
cargo xplm install --release --global                             # optimized, into Resources/plugins/
cargo xplm install --aircraft "Laminar Research/Cessna 172 SP"    # into that aircraft
cargo xplm install --scenery "KSEA Demo Area"                     # into that scenery package
cargo xplm install --release --out-dir dist                       # into dist/, not X-Plane
```

It does these steps:

1. It finds X-Plane, and where in it to install, and prints both. It does this before building, so a wrong folder doesn't wait for a long build.
2. It runs `cargo build`, with the options you gave.
3. It copies the library into place as `<name>/<platform>/<name>.xpl`, and your assets folder (if any) as `<name>/assets/`.
4. It prints the paths it wrote.

Then restart X-Plane, or reload the plugin (for example with `reload_this_plugin` from a menu, as in [Menus](./8_Menus.md)).

The plugin is named after your library. A package called `my-plugin` builds `my_plugin.xpl`, in a folder called `my_plugin`.

### Where It Installs

| Scope | [Plugins folder](./Glossary.md#plugins-folder) | Flag | X-Plane loads it |
| --- | --- | --- | --- |
| Global | `Resources/plugins/` | `--global` | for every flight |
| Aircraft | `Aircraft/<path>/plugins/` | `--aircraft <path>` | with that aircraft |
| Scenery | `Custom Scenery/<package>/plugins/` | `--scenery <package>` | with that scenery package |

- `--aircraft` takes the aircraft's folder under `Aircraft/`, with `/` on every platform.
- `--scenery` takes a package's folder name in `Custom Scenery/`.
- **With no flag**, the command asks whether to install globally, into an aircraft or into a scenery package. It shows a list you can filter by typing, with your last few choices first. Esc cancels. Without a terminal (in a script), it installs globally.

### Which X-Plane

The first of these that applies wins:

1. `--xplane <path>`.
2. The `XPLANE_DIR` environment variable.
3. The X-Plane installer's list of X-Plane folders. If it lists several, the command asks.
4. `~/X-Plane 12` (`C:\X-Plane 12` on Windows).

A folder counts as X-Plane if it has `Resources/plugins/` inside. A folder you name with `--xplane` or `XPLANE_DIR` must be one, or the command stops, so a typo never installs somewhere else.

### Assets

Objects, textures, sounds and other files your plugin needs can be installed with it. Name the folder in your `Cargo.toml`:

```toml
[package.metadata.xplm]
assets = "assets"
```

It's copied to the plugin's `assets/` folder on every install. Files are overwritten, but files you've removed are left in the installed copy.

**Find assets next to the plugin,** not at a fixed path, so the plugin works in every scope:

- `plugin_folder()` gives the plugin's own folder (the one holding `mac_x64/` and the rest), or `None` if X-Plane has no path for it. Join `assets` and the file name to it.
- For files X-Plane loads itself (such as `load_object`), turn that path into one relative to the X-Plane folder with `FilePathUtilities::xplane_relative_path`.

Both work from `plugin_start` on. The library's [`ex17_jumping_giant`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex17_jumping_giant.rs) uses them. Whether X-Plane on Windows accepts the `/` in `xplane_relative_path`'s paths is unknown.

### Reinstalling While X-Plane Runs

- **On macOS, it's safe.** The command writes the new `.xpl` to a temporary file and renames it over the old one. Overwriting a loaded plugin in place would make macOS kill X-Plane.
- **On Windows, a loaded plugin can't be replaced.** The command says so. Quit X-Plane (or disable the plugin) and try again.

### All the Options

| Option | Does |
| --- | --- |
| `--release` | Build with the release profile. |
| `-F`, `--features <list>` | Turn on features (comma-separated, or the flag repeated). |
| `--no-default-features` | Don't turn on the package's default features. |
| `-p`, `--package <name>` | In a workspace, the package to build. |
| `--manifest-path <path>` | The package's `Cargo.toml`. |
| `--example <name>` | Build this example (a `cdylib`) instead of the library. Its `required-features` are added for you. |
| `--global`, `--aircraft <path>`, `--scenery <package>` | Where to install (see above). |
| `--xplane <path>` | The X-Plane folder. |
| `--out-dir <path>` | Write the plugin folder under `<path>` instead of installing it. Needs no X-Plane, and can't be used with `--xplane` or a scope flag. |
| `--universal` | On macOS, builds one plugin for both Apple Silicon and Intel Macs. |
| `--exact` | In the list, match what you type exactly instead of loosely. |

`cargo xplm install --help` lists them too. The [`cargo-xplm` README](https://crates.io/crates/cargo-xplm) has the details, such as the list's keys, where your recent choices are kept, and the limits.

### Moving from `cargo-xplm-install`

Before its first release, the command was called `cargo-xplm-install`, installed from GitHub and run as `cargo xplm-install`. If you have it, swap it for the new one:

```sh
cargo uninstall cargo-xplm-install
cargo install cargo-xplm
```

Then run `cargo xplm install` with the same options as before, and rename `[package.metadata.xplm-install]` to `[package.metadata.xplm]` in your `Cargo.toml`. Until you do, the old table still works, with a warning asking you to rename it. If both tables set `assets`, the new one wins. Your recent choices carry over: until `cargo-xplm` has saved its own list, it reads the old one.

## Installing by Hand

Build with `cargo build --release`, then copy the library from `target/release/` into a plugins folder, renamed:

| Platform | Cargo builds | Install as |
| --- | --- | --- |
| macOS | `lib<name>.dylib` | `<plugins folder>/<name>/mac_x64/<name>.xpl` |
| Windows | `<name>.dll` | `<plugins folder>/<name>/win_x64/<name>.xpl` |
| Linux | `lib<name>.so` | `<plugins folder>/<name>/lin_x64/<name>.xpl` |

The folder is called `mac_x64` on Apple Silicon Macs too, because it's X-Plane's name for macOS.

**On macOS, don't copy over a plugin X-Plane has loaded.** Copy to a new name next to it, then rename it over the old one.

If the plugin doesn't appear in **Plugins → Plugin Admin**, look in [`Log.txt`](./Glossary.md#logtxt) for the reason.

## X-Plane Versions and Cargo Features

**A plugin needs the X-Plane version of the newest SDK function it calls.** If X-Plane doesn't have a function the plugin uses, the whole plugin fails to load, before any of its code runs. `Log.txt` then shows only an error from the operating system.

`xplm-oxide` marks every function newer than XPLM 4.0 with a [Cargo feature](./Glossary.md#cargo-feature), one per [SDK level](./Glossary.md#sdk-level):

| Feature | SDK level | Needs X-Plane | `SdkVersion` |
| --- | --- | --- | --- |
| (none) | XPLM 4.0 | 12.04 | `V400` |
| `xplm410` | XPLM 4.1 | 12.1.0 | `V410` |
| `xplm420` | XPLM 4.2 | 12.3.0 | `V420` |
| `xplm430` | XPLM 4.3 | 12.4.0 | `V430` |
| `xplm440` | XPLM 4.4 | 12.4.4 | `V440` |

Each feature turns on the ones above it. **All are on by default**, so every wrapper is there, and a plugin needs whatever its newest call needs. Each wrapper's documentation says which X-Plane it needs, and so does this book.

Only the functions a plugin calls count. A plugin that uses only [datarefs](./Glossary.md#dataref), commands, menus and [flight loops](./Glossary.md#flight-loop) runs on X-Plane 12.04, even with the default features.

### Targeting an Older X-Plane

Turn the defaults off and choose a level:

```toml
[dependencies]
# Runs on X-Plane 12.3.0 or newer. Using an XPLM 4.3 or 4.4 function is now a compile error.
xplm-oxide = { version = "0.2", default-features = false, features = ["xplm420"] }
```

Now the compiler stops you calling anything too new. With `default-features = false` and no level at all, the plugin runs on X-Plane 12.04.

**Windows need X-Plane 12.4.4.** They draw with [Panel Graphics](./Glossary.md#panel-graphics), and `xplm-oxide` doesn't wrap X-Plane's older drawing, so a plugin for an older X-Plane can't have windows or Dear ImGui.

Then tell the plugin the oldest X-Plane it supports, with the `MINIMUM_SDK` constant of the `Plugin` [trait](./Glossary.md#trait):

```rust,ignore
impl Plugin for MyPlugin {
    // Built with `features = ["xplm420"]`: on X-Plane older than 12.3.0, log why and don't start.
    const MINIMUM_SDK: SdkVersion = SdkVersion::V420;
    // ...
}
```

On an older X-Plane, the plugin doesn't start, and writes a line like this to `Log.txt`:

```text
My Plugin: needs X-Plane 12.3.0 (XPLM 4.2); this X-Plane reports version 12102 (XPLM 4.1.2). Not starting.
```

The default, `SdkVersion::V400`, accepts any X-Plane 12.

**To use something newer only when it's there,** ask with `require_sdk_version`:

```rust,ignore
match require_sdk_version(SdkVersion::V430) {
    Ok(()) => log!("appendix: XPLM 4.3 is here\n"),
    Err(err) => log!("appendix: carrying on without XPLM 4.3: {err}\n"),
}
```

This only helps if the plugin still loads, so its features must match what it calls.

X-Plane 12.4.0 reports its [SDK](./Glossary.md#sdk) version as 4.2.1, though it has XPLM 4.3. `xplm-oxide` counts it as 4.3 ([SDK discrepancy 2](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#2-x-plane-1240-reports-xplm-421)).

So far, plugins built this way have been run only on X-Plane 12.4.4. Loading on older versions follows from how the linkers and loaders work, but hasn't been tested.

### Checking What a Built Plugin Needs

The library's repository has a script that reads a built plugin and lists the SDK functions it uses that are newer than XPLM 4.0, and the X-Plane version it needs. Run it from a copy of the [`xplm-oxide` repository](https://github.com/inner-marker/xplm-oxide):

```sh
python3 scripts/check_xplane_version.py path/to/my_plugin.xpl     # or a folder of .xpl files
```

With `--max-level 420`, it fails if a plugin needs more than XPLM 4.2, which is useful in automated builds. It has been checked only on macOS.

## Shipping a Plugin

To give a plugin to other people:

1. **Build a release** into a folder of its own:

   ```sh
   cargo xplm install --release --out-dir dist
   ```

   This writes `dist/<name>/<platform>/<name>.xpl`, and `dist/<name>/assets/` if the plugin has assets.

2. **On macOS, build for both kinds of Mac** with `--universal`, so the plugin runs on Apple Silicon and Intel Macs. It needs the other Mac target installed first, for example `rustup target add x86_64-apple-darwin` on an Apple Silicon Mac.

3. **For Windows and Linux,** run the same command on those systems, and put their `win_x64/` and `lin_x64/` folders next to `mac_x64/` in the same `<name>` folder.

4. **Zip the `<name>` folder.** Users unzip it into a plugins folder, either `X-Plane 12/Resources/plugins/` for every flight, or an aircraft's or scenery package's `plugins/` folder.

5. **Say which X-Plane it needs.** That's set by the newest SDK level it uses (see [X-Plane Versions](#x-plane-versions-and-cargo-features)). `check_xplane_version.py` tells you.

Old-style "fat" plugins (`mac.xpl`, `win.xpl` and `lin.xpl` side by side in one folder) aren't produced.
