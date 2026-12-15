# Utilities

The [SDK](./Glossary.md#sdk) has a set of small, unrelated tools. They cover X-Plane's folders, its version, language and Pro license status, saving and loading situations, speaking a line, reloading the scenery, and extra logging. They come from the SDK's `XPLMUtilities` header, as [commands](./Glossary.md#command) do (the [Commands](./5_Commands.md) chapter).

The library's matching examples are [`ex6_file_path_utilities`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex6_file_path_utilities.rs) and [`ex8_utilities`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex8_utilities.rs).

## The Code

This plugin logs X-Plane's version, language and folders when it starts, and lists its own folder. It creates a command, `example/utilities/say_hello`, that speaks a line. While you're developing (a debug build), it also asks X-Plane to report SDK calls the plugin gets wrong:

```rust,no_run
use xplm_oxide::prelude::*;

/// The command this plugin creates. It speaks a line.
const SPEAK_COMMAND: &str = "example/utilities/say_hello";

#[xplm_plugin(
    name = "Utilities Plugin in Rust",
    signature = "com.example.utilities",
    description = "Logs X-Plane's version, language and folders, and speaks on a command.",
    new = UtilitiesPlugin::new,
)]
pub struct UtilitiesPlugin {
    speak_handler: Option<CommandHandler>,
}

impl UtilitiesPlugin {
    fn new() -> Self {
        Self {
            speak_handler: None,
        }
    }
}

/// Runs when the command is released. It needs no plugin state, so it's a plain function.
fn on_speak(phase: CommandPhase) -> CommandHandlerResult {
    if phase == CommandPhase::End {
        speak_string("Hello from the utilities plugin.".to_owned());
    }
    CommandHandlerResult::Continue
}

/// Log which X-Plane this is, and its language.
fn log_versions() {
    let (xplane_version, xplm_version, _host) = get_versions();
    log!("utilities: X-Plane {xplane_version}, XPLM {xplm_version}\n");

    match get_language() {
        Some(language) => log!("utilities: language {language}\n"),
        None => log!("utilities: language unknown\n"),
    }
}

/// Log X-Plane's folders, and the plugin's own.
fn log_folders() {
    let paths = FilePathUtilities::new();
    log!("utilities: X-Plane folder {}\n", paths.get_system_path());
    log!("utilities: preferences file {}\n", paths.get_prefs_path());

    let Some(folder) = plugin_folder() else {
        log!("utilities: X-Plane has no folder for this plugin\n");
        return;
    };
    log!("utilities: plugin folder {}\n", folder.display());

    // List the plugin's folder: its platform folder, and `assets/` if it has one.
    match paths.get_directory_contents(&folder.to_string_lossy()) {
        Ok(names) => log!("utilities: it contains {names:?}\n"),
        Err(err) => log!("utilities: couldn't list it: {err}\n"),
    }
}

impl Plugin for UtilitiesPlugin {
    fn plugin_start(&mut self) {
        // While developing, ask X-Plane to report wrong SDK calls. Never in a release build.
        #[cfg(debug_assertions)]
        set_error_callback(|message: String| {
            log!("utilities: SDK error: {message}\n");
        });

        log_versions();
        log_folders();

        match Command::create(SPEAK_COMMAND, "Say hello (book example)") {
            Ok(command) => self.speak_handler = Some(command.register_handler_fn(true, on_speak)),
            Err(err) => log!("utilities: couldn't create {SPEAK_COMMAND}: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.speak_handler = None;
        #[cfg(debug_assertions)]
        clear_error_callback();
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

In [`Log.txt`](./Glossary.md#logtxt) you'll see lines like these (the numbers and folders depend on your X-Plane):

```text
utilities: X-Plane 12441, XPLM 440
utilities: language English
utilities: X-Plane folder /Users/pilot/X-Plane 12/
utilities: plugin folder /Users/pilot/X-Plane 12/Resources/plugins/utilities_plugin
utilities: it contains ["mac_x64"]
```

The rest of this chapter takes the tools one at a time.

## Folders and Files

`FilePathUtilities` gathers the SDK's path functions. Make one with `FilePathUtilities::new()`, then call its methods:

| Method | Returns |
| --- | --- |
| `get_system_path()` | The X-Plane folder, ending with a separator, for example `/Users/pilot/X-Plane 12/`. |
| `get_prefs_path()` | The full path of a file in X-Plane's preferences folder. Remove the file name to get the folder. |
| `get_directory_contents(path)` | The names of the files and folders in `path`, as a `Result<Vec<String>, FilePathUtilitiesError>`. |
| `extract_file_and_path(full_path)` | `(folder, file name)` for a full path. |
| `get_directory_separator()` | `/` on macOS and Linux, `\` on Windows. |
| `xplane_relative_path(path)` | `path` relative to the X-Plane folder, if it's inside it (see below). |

Because `#[xplm_plugin]` turns on [native paths](./Glossary.md#native-paths), these are ordinary paths that Rust's `std::path` and `std::fs` understand. So you can use `std` for the rest, such as `Path::join` instead of adding separators by hand, or `std::fs::read_dir` instead of `get_directory_contents`.

### The Plugin's Own Folder

`plugin_folder()` returns the plugin's own folder, the one that holds its platform folder (`mac_x64/`, `win_x64/` or `lin_x64/`). It's an `Option<PathBuf>`, `None` if X-Plane has no path for the plugin. It works in `plugin_start`.

Use it to find files you ship with the plugin. Don't build the path from the X-Plane folder. The plugin may be installed in `Resources/plugins/`, in an aircraft, or in a scenery package, and `plugin_folder()` finds it in all three.

`cargo xplm-install` installs a folder of your files next to the plugin as `assets/`. Name the folder in your `Cargo.toml`:

```toml
[package.metadata.xplm-install]
assets = "assets"
```

A file your plugin reads itself, with `std::fs`, can use the full path:

```rust,ignore
let notes = plugin_folder().map(|folder| folder.join("assets").join("notes.txt"));
```

A file that **X-Plane** loads for you, such as a 3D object, needs a path relative to the X-Plane folder instead. `xplane_relative_path` makes one, with `/` between the parts on every platform:

```rust,ignore
let object = plugin_folder()
    .map(|folder| folder.join("assets").join("giant.obj"))
    .and_then(|path| FilePathUtilities::new().xplane_relative_path(&path));
```

## Situations and Replays

X-Plane can save the current flight as a **situation** (a starting point you can load later) or a **replay**. A plugin can save and load both:

```rust,ignore
if let Err(err) = save_data_file(DataFileType::Situation, "Output/situations/example.sit") {
    log!("couldn't save the situation: {err}\n");
}
if let Err(err) = load_data_file(DataFileAction::LoadSituation("Output/situations/example.sit")) {
    log!("couldn't load the situation: {err}\n");
}
```

- `save_data_file(file_type, path)` saves a `DataFileType::Situation` or `DataFileType::ReplayMovie`.
- `load_data_file(action)` loads one with `DataFileAction::LoadSituation(path)` or `DataFileAction::LoadReplayMovie(path)`, or clears the replay with `DataFileAction::ClearReplayMovie`.

The paths are relative to the X-Plane folder.

**These functions report only one error, a path with a NUL byte in it.** X-Plane's own result isn't checked yet, so a file that doesn't exist, or doesn't load, isn't reported as an error.

**Don't load a situation or replay from an after-flight-model flight loop.** Loading one changes the flight, and the SDK says not to change the flight after the flight model. A menu or command handler is fine. [Flight Loops](./3_Flight_Loops.md) explains the phases.

## X-Plane's Version

```rust,ignore
let (xplane_version, xplm_version, _host) = get_versions();
```

`get_versions` returns three things:

- **The X-Plane version**, as a number. For example, X-Plane 12.4.4 reports `12441`.
- **The [SDK level](./Glossary.md#sdk-level)**, as a number. For example, XPLM 4.4.0 is `440`.
- **The host application**, an `Option<HostApplicationID>`. It's always X-Plane now. The SDK once ran in other Laminar Research programs too.

**To check that X-Plane is new enough**, don't compare the numbers yourself. Use `require_sdk_version`, which returns an error that says which X-Plane is needed:

```rust,ignore
if let Err(err) = require_sdk_version(SdkVersion::V420) {
    log!("weather changes turned off: {err}\n");
}
```

It also allows for a mistake in X-Plane 12.4.0, which reports XPLM 4.2.1 though it has the 4.3 functions ([SDK discrepancy 2](https://github.com/inner-marker/xplm-oxide/blob/master/docs/sdk-discrepancies.md#2-x-plane-1240-reports-xplm-421)). To refuse to start altogether on an older X-Plane, set `Plugin::MINIMUM_SDK` instead (see [The `Plugin` Trait](./2_Barebones.md#the-plugin-trait)).

## X-Plane's Language

```rust,ignore
match get_language() {
    Some(language) => log!("utilities: language {language}\n"),
    None => log!("utilities: language unknown\n"),
}
```

`get_language` returns the language X-Plane's menus are in, as an `Option<LanguageCode>`, such as `English`, `French` or `German`. It's `None` if X-Plane reports a language `xplm-oxide` doesn't know. Use it to show your plugin's text in the same language.

## Pro License Status

```rust,ignore
match get_pro_license_status() {
    Some(ProLicenseStatus::Licensed) => log!("utilities: Pro license active\n"),
    Some(ProLicenseStatus::Unknown) => log!("utilities: license check not finished yet\n"),
    // `ProLicenseStatus` is `#[non_exhaustive]`, so a catch-all arm is needed.
    Some(status) => log!("utilities: no Pro license ({status:?})\n"),
    None => log!("utilities: a license status this SDK doesn't define\n"),
}
```

`get_pro_license_status` says whether X-Plane is running under a Professional-use license. It returns an `Option<ProLicenseStatus>`, which is `None` for a value the SDK doesn't define. It needs X-Plane 12.4.4 (XPLM 4.4, the `xplm440` [feature](./Glossary.md#cargo-feature), on by default).

| `ProLicenseStatus` | Means |
| --- | --- |
| `Unknown` | X-Plane hasn't finished its license check yet. |
| `NotLicensed` | No Pro license is active. Demo and Home installs report this. |
| `Licensed` | A Pro license is active. |

`ProLicenseStatus` is marked `#[non_exhaustive]`, because a later SDK may add values. So a `match` on it needs a catch-all arm, such as `Some(status)` above.

**A global plugin sees `Unknown` at first.** X-Plane finishes its license check after global plugins get `plugin_start` and `plugin_enable`. Then it sends every plugin the [message](./Glossary.md#message) `XPLMMessage::ProLicenseChanged(status)`. In the library's test, that came about 2 s after `plugin_enable`. X-Plane sends it again whenever the status changes, for example when the user enters a product key. Handle it in `plugin_receive_message`:

```rust,ignore
fn plugin_receive_message(&mut self, msg: PluginMessage) {
    if msg.from == XPLM_PLUGIN_XPLANE
        && let Some(XPLMMessage::ProLicenseChanged(status)) =
            XPLMMessage::from_raw(msg.message, msg.as_ptr())
    {
        log!("utilities: Pro license status is now {status:?}\n");
    }
}
```

[Plugin State and Messages](./7_Plugin_State_and_Messages.md#messages-from-x-plane) covers messages in full.

Aircraft plugins load after the check, and see a settled value at once. If `plugin_start` already sees a settled value, don't wait for the message. X-Plane sent it before your plugin loaded.

The library's [`ex8_utilities`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex8_utilities.rs) logs the status at enable and on each message.

## Speaking

```rust,ignore
speak_string("Hello from the utilities plugin.".to_owned());
```

`speak_string` shows the text over the simulator and speaks it, if the user has text-to-speech turned on. It returns straight away, without waiting for the speech to finish. X-Plane may neither show nor speak it, depending on the user's settings.

## Reloading the Scenery

```rust,ignore
reload_scenery();
```

`reload_scenery` reloads the scenery from disk, the same as **Developer → Reload Scenery**. It picks up newly installed scenery.

## More Logging

The [logging macros](./2_Barebones.md#logging) are what you'll normally use. There are three more ways to log:

- **`debug_string(text)`** writes to `Log.txt` directly, with no plugin log file. X-Plane writes the file to disk straight away, which costs time, so don't use it for routine logging.
- **`dbg_xp!` and `dbg_xp_msg!`** log with the plugin's name, the source file and the line number in front, like Rust's `dbg!`. They log only in debug builds. In a release build they do nothing, and their arguments aren't worked out. So use them for progress messages while you develop, and `log!` for anything a user may need to see, such as errors.

**Don't fill `Log.txt`.** X-Plane and every plugin share it, and the SDK asks plugins not to leave routine diagnostic logging on in a plugin they ship. It hides other people's errors.

## Catching Wrong SDK Calls

```rust,ignore
#[cfg(debug_assertions)]
set_error_callback(|message: String| {
    log!("utilities: SDK error: {message}\n");
});
```

`set_error_callback` asks X-Plane to tell your plugin when it makes a call the SDK doesn't allow. The [closure](./Glossary.md#closure) gets X-Plane's message. `clear_error_callback` removes it.

It's a tool for development, not for a plugin you ship:

- Turning it on may turn on extra checks in X-Plane that slow it down. Hence `#[cfg(debug_assertions)]`, so it's in debug builds only.
- The only useful response is to fix your code, so there's nothing for it to do on a user's computer.
- Don't call the SDK from inside the [callback](./Glossary.md#callback). Log the message, and nothing else.
- A plugin has one error callback. Setting another replaces it.
