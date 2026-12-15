// Chapter 21, Sound: the fragments, checked here. Not a whole program in the book.
use xplm_oxide::prelude::*;

#[xplm_plugin(
    name = "Chapter 21 fragments",
    signature = "com.example.ch21-fragments",
    description = "The chapter's fragments, compiled."
)]
#[derive(Default)]
pub struct MyPlugin {
    sounds: Vec<PlayingSound>,
}

/// Twice the chime's sample rate.
const CHIME_OCTAVE_UP_HZ: f32 = 44_100.0;

/// A sound file in the plugin's own `assets/` folder: `<plugin folder>/assets/chime.wav`.
fn load_chime() -> Result<PcmSound, String> {
    // The plugin reads the file itself, so a full path is fine.
    let path = plugin_folder()
        .ok_or("X-Plane has no path for this plugin")?
        .join("assets")
        .join("chime.wav");
    let bytes = std::fs::read(&path).map_err(|err| format!("{}: {err}", path.display()))?;
    PcmSound::from_wav(&bytes).map_err(|err| format!("{}: {err}", path.display()))
}

/// Half as loud, an octave up, and pointing north.
fn change(sound: &PlayingSound) -> Result<(), SoundError> {
    sound.set_volume(0.5)?;
    // The pitch is a sample rate: the chime's own (22 050 Hz) is normal, twice it an octave up.
    sound.set_pitch(CHIME_OCTAVE_UP_HZ)?;
    // Full volume within 30° of north (-Z), a quarter beyond 90°.
    sound.set_cone(30.0, 90.0, 0.25, [0.0, 0.0, -1.0])?;
    Ok(())
}

/// Back to a plain sound, the same in every direction and at every distance.
fn flatten(sound: &PlayingSound) {
    match sound.make_2d() {
        Ok(()) => {}
        // The sound is over (or X-Plane rebuilt its sound system): the handle is no use now.
        Err(SoundError::Finished) => log!("sound: already over\n"),
        Err(err) => log!("sound: {err}\n"),
    }
}

/// Keep the plugin's sounds (`PlayingSound`s) only while they play.
fn forget_finished(sounds: &mut Vec<PlayingSound>) {
    sounds.retain(PlayingSound::is_playing);
}

impl Plugin for MyPlugin {
    fn plugin_start(&mut self) {}
    fn plugin_stop(&mut self) {}

    fn plugin_enable(&mut self) {
        let chime = match load_chime() {
            Ok(chime) => chime,
            Err(err) => {
                log!("sound: {err}\n");
                return;
            }
        };
        match chime.play(AudioBus::Interior, false) {
            Ok(sound) => {
                if let Err(err) = change(&sound) {
                    log!("sound: {err}\n");
                }
                flatten(&sound);
                self.sounds.push(sound);
            }
            Err(err) => log!("sound: {err}\n"),
        }
        forget_finished(&mut self.sounds);
    }

    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
