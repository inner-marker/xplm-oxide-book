// Chapter 6, Utilities: the fragments marked `ignore` in the chapter that aren't part of the whole
// sample, checked here. Not shown in the book as a whole program.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Utilities Fragments",
    signature = "com.example.utilities_fragments",
    description = "Compile check for chapter 6's fragments."
)]
#[derive(Default)]
pub struct FragmentsPlugin;

fn assets() {
    // A file the plugin reads itself: a full path is fine.
    let notes = plugin_folder().map(|folder| folder.join("assets").join("notes.txt"));
    if let Some(notes) = notes {
        match std::fs::read_to_string(&notes) {
            Ok(text) => log!("read {} bytes\n", text.len()),
            Err(err) => log!("couldn't read {}: {err}\n", notes.display()),
        }
    }

    // A file X-Plane loads: it wants a path relative to the X-Plane folder.
    let object = plugin_folder()
        .map(|folder| folder.join("assets").join("giant.obj"))
        .and_then(|path| FilePathUtilities::new().xplane_relative_path(&path));
    if let Some(object) = object {
        log!("load it as {object}\n");
    }
}

fn data_files() {
    if let Err(err) = save_data_file(DataFileType::Situation, "Output/situations/example.sit") {
        log!("couldn't save the situation: {err}\n");
    }
    if let Err(err) = load_data_file(DataFileAction::LoadSituation("Output/situations/example.sit")) {
        log!("couldn't load the situation: {err}\n");
    }
}

fn versions() {
    if let Err(err) = require_sdk_version(SdkVersion::V420) {
        log!("weather changes turned off: {err}\n");
    }
}

fn misc() {
    reload_scenery();
    debug_string("utilities: flushed to Log.txt straight away\n");
    let answer = 42;
    dbg_xp!("utilities: {}", answer);
    dbg_xp_msg!("utilities: only in debug builds");
}

fn pro_license() {
    match get_pro_license_status() {
        Some(ProLicenseStatus::Licensed) => log!("utilities: Pro license active\n"),
        Some(ProLicenseStatus::Unknown) => log!("utilities: license check not finished yet\n"),
        // `ProLicenseStatus` is `#[non_exhaustive]`, so a catch-all arm is needed.
        Some(status) => log!("utilities: no Pro license ({status:?})\n"),
        None => log!("utilities: a license status this SDK doesn't define\n"),
    }
}

impl Plugin for FragmentsPlugin {
    fn plugin_start(&mut self) {
        assets();
        data_files();
        versions();
        misc();
        pro_license();
    }
    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, msg: PluginMessage) {
        if msg.from == XPLM_PLUGIN_XPLANE
            && let Some(XPLMMessage::ProLicenseChanged(status)) =
                XPLMMessage::from_raw(msg.message, msg.as_ptr())
        {
            log!("utilities: Pro license status is now {status:?}\n");
        }
    }
}
