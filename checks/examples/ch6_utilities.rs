// Chapter 6, Utilities. Combines parts of `ex6_file_path_utilities` and `ex8_utilities` in xplm-oxide.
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
