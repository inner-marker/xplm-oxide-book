# Utilities

The XPLMUtilities header file from X-Plane's ADK provides a few categories of functionality.

- [Commands](5_commands.md) (covered in previous chapter)
- File Path Utilities
- Saving and Loading Situation & Replay Files
- Error Callbacks
- Version Information
- Language Information
- Debug String
- Speak String
- Reload Scenery

There are functions in the XPLMUtilities header file that are depricated, and so will not be implimented by the xplm crate. These depricated functions all under the section X-PLANE USER INTERACTION at [this link](https://developer.x-plane.com/sdk/XPLMUtilities/).

## File Path Utilities

For reasons of organization, the variuous functions for working with X-Plane's file path utilities are implimented as methods of the `FilePathUtilities` struct.

### Get System Path

```rust
let system_path = FilePathUtilities::get_system_path();
```

### Get Prefrences Path

```rust
let prefrences_path = FilePathUtilities::get_prefrences_path();
```

### Get Directory Separator

```rust
let directory_separator = FilePathUtilities::get_directory_separator();
```

### Extract File and Path

Note that this function returns a tuple where the first element contains the full path including the file name, and the second element contains just the file name.

```rust
let (full_path, file_name) = FilePathUtilities::extract_file_and_path("path/to/file.txt");
```

### Get Directory Contents

```rust
let directory_contents = FilePathUtilities::get_directory_contents("path/to/directory");
```

## Data Files

You can load and save two types of data files using the X-Plane API: replay and situation files.

### Loading

You must specify an enum to indicate what you wish to accomplish. The function takes a `DataFileAction`  and passes the correct underlying data to the X-Plane API.

Note that the file path is relative to the root X-Plane directory. For example, if you have a replay file in the `output/replays` directory, you would specify the path as `output/replays/my_replay.rep`.

```rust
// Load a replay file
use xplm_oxide::*;
let result = load_data_file(DataFileAction::LoadReplayMovie("path/to/replay/file.rep"));

// clear the replay
let result = load_data_file(DataFileAction::ClearReplayMovie);

// Load a situation file
let result = load_data_file(DataFileAction::LoadSituation("path/to/situation/file.sit"));
```

### Saving

Here, you must specify the path at which to store the file and the file type. The file type is specified as an `DataFileType` enum.

```rust
// Store a replay file
use xplm_oxide::*;
let result = save_data_file(DataFileType::ReplayMovie, "path/to/replay/file.rep");

// Store a situation file
let result = save_data_file(DataFileType::Situation, "path/to/situation/file.sit");
```

## Version Information

You can ask X-Plane for its verion. X-Plane will tell you the simulator version, the SDK version, and the host application ID.

It was origionally intented that the X-Plane SDK could be used to build plugins for other projects by Austim Meyer and Laminar Research. However, currently, the SDK is only used for X-Plane. The host application ID will essentally always tell you that it is X-Plane.

The X-Plane verion is an integer without the decimal points. For example, X-Plane 12.4.2r2 returns 124201.

The SDK verion is also an integer without the decimal points. For example, SDK version 4.3.0 returns returns 40300.

```rust
let (xplane_version, xplm_version, host_app_id) = get_versions();

assert_eq!(xplane_version, 124201); // 12.4.2r1 -> 124201
assert_eq!(xplm_version, 430); // 4.3.0 -> 430
assert_eq!(host_app_id, Some(HostApplicationID::XPlane)); // Host application is X-Plane
```

## Speak String

X-Plane has a text-to-speech engine that can be used to speak a string. X-Plane uses its text-to-speach engine to speak the string passed in. Also, in X-Plane 12, the string is added to the ATC Window under the Transmission Log.

```rust
let text = "Hello, this is a test of X-Plane's text-to-speech engine.";
speak_string(text);
```

## Reload Scenery

X-Plane offers multiple ways to reload scenery. The `reload_scenery()` function will reload the scenery in the same way as selecting the "Reload Scenery" menu item under the Developer menu in X-Plane.

```rust
reload_scenery();
```

## Debug String

You can use the `debug_string()` function to send a string to the X-Plane log file and the Developer log viewer in the sim.

The xplm-oxide crate offers additonal functionality that builds on the basic functionality. This function and example demonstrate the basic functionality only.

From X-Plane's documentation:
> Please do not leave routine diagnostic logging enabled in your shipping plugin. The X-Plane Log file is shared by X-Plane and every plugin in the system, and plugins that (when functioning normally) print verbose log output make it difficult for developers to find error conditions from other parts of the system.

```rust
let text = "Hello, this is a test of X-Plane's debug string functionality.";
#[cfg(debug_assertions)] // Use this so it only runs in `dev` builds.
debug_string(text);
```

## Language Information

X-Plane makes an API available to get the simulator's set language.

xplm-oxide provides an enum `LanguageCode` for the language. Also, the `get_language()` function returns an `Option<LanguageCode>`.

```rust
let language = get_language();
match language {
    Some(lang) => {
        println!("X-Plane's language is set to: {}", lang);
    },
    None => {
        println!("X-Plane's language is set to an unknown value.");
    }
}
```

## Error Callbacks

Section work in progress.
