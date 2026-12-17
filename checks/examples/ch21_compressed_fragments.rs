// Chapter 21, Sound: the compressed-file fragment (needs the `ogg` feature), checked here.
// Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 21 compressed fragments",
    signature = "com.example.ch21-compressed-fragments",
    description = "The chapter's Ogg fragment, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    wind: Option<PcmSound>,
}

/// A looping wind sound in the plugin's `assets/` folder: `<plugin folder>/assets/wind.ogg`.
/// Needs the `ogg` feature.
fn load_wind() -> Result<PcmSound, String> {
    let path = plugin_folder()
        .ok_or("X-Plane has no path for this plugin")?
        .join("assets")
        .join("wind.ogg");
    let bytes = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    PcmSound::from_ogg(&bytes).map_err(|err| format!("{}: {err}", path.display()))
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {
        match load_wind() {
            Ok(wind) => self.wind = Some(wind),
            Err(err) => log!("sound: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {}
    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
