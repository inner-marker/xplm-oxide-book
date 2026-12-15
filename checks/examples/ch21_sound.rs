// Chapter 21, Sound. Like `ex17_jumping_giant`'s thud, with a tone made in code.
use xplm_oxide::prelude::*;

const MENU_NAME: &str = "Sound";

/// What a menu item does.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Beep,
    StartTone,
    StopTone,
}

/// The menu, in order: each item's name and action.
const MENU: [(&str, Action); 3] = [
    ("Beep", Action::Beep),
    ("Start tone here", Action::StartTone),
    ("Stop tone", Action::StopTone),
];

/// The tone: 441 Hz (exactly 50 samples a cycle at 22 050 samples a second), half a second long.
const SAMPLE_RATE_HZ: u32 = 22_050;
const TONE_HZ: i64 = 441;
const LENGTH_MS: i64 = 500;
/// The loudest sample, out of 32 767: loud, but well short of distorting.
const PEAK: i64 = 12_000;
/// Fade in and out over 10 ms, so the tone doesn't click as it starts and stops.
const FADE_MS: i64 = 10;
/// A 3-D tone is at full volume within 10 m, fading out towards 500 m.
const FADE_DISTANCE_M: (f32, f32) = (10.0, 500.0);

#[xplm_plugin(
    name = "Sound Plugin in Rust",
    signature = "com.example.sound",
    description = "Plays a tone made in code, as a beep and in 3-D at the aircraft.",
    new = SoundPlugin::new,
)]
pub struct SoundPlugin {
    menu: Option<Menu>,
    plugins_menu_item: Option<(MenuID, MenuItemIndex)>,
    /// Each menu item's index and action.
    items: Vec<(MenuItemIndex, Action)>,
    /// The tone's samples, made once and played many times.
    tone: Option<PcmSound>,
    /// The looping tone, while it plays: the handle that stops it.
    looping: Option<PlayingSound>,
}

impl SoundPlugin {
    fn new() -> Self {
        Self {
            menu: None,
            plugins_menu_item: None,
            items: Vec::new(),
            tone: None,
            looping: None,
        }
    }

    fn on_menu(&mut self, item: Option<MenuItemIndex>) {
        let action = self
            .items
            .iter()
            .find(|(index, _)| Some(*index) == item)
            .map(|&(_, action)| action);
        let Some(action) = action else {
            return;
        };
        let Some(tone) = self.tone.clone() else {
            log!("sound: no tone to play\n");
            return;
        };
        match action {
            Action::Beep => beep(&tone),
            Action::StartTone => {
                self.stop_tone();
                match tone_at_aircraft(&tone) {
                    Ok(sound) => self.looping = Some(sound),
                    Err(err) => log!("sound: couldn't play the tone: {err}\n"),
                }
            }
            Action::StopTone => self.stop_tone(),
        }
    }

    /// Stop the looping tone, if it's playing.
    fn stop_tone(&mut self) {
        if let Some(sound) = self.looping.take() {
            match sound.stop() {
                // `Finished`: it had already ended, e.g. X-Plane rebuilt its sound system.
                Ok(()) | Err(SoundError::Finished) => {}
                Err(err) => log!("sound: couldn't stop the tone: {err}\n"),
            }
        }
    }

    fn create_menu(&mut self) -> Result<(), String> {
        let plugins_menu = get_plugin_menu_id().ok_or("no Plugins menu")?;
        let parent_item = append_item_to(plugins_menu, MENU_NAME).map_err(|err| err.to_string())?;
        self.plugins_menu_item = Some((plugins_menu, parent_item));
        let mut menu = Menu::create_with_plugin_handler::<Self>(
            MENU_NAME,
            Some(plugins_menu),
            parent_item.as_raw(),
            Self::on_menu,
        )
        .map_err(|err| err.to_string())?;
        for (name, action) in MENU {
            let index = menu.append_item(name).map_err(|err| err.to_string())?;
            self.items.push((index, action));
        }
        self.menu = Some(menu);
        Ok(())
    }
}

/// The tone's samples: a triangle wave (a soft, flute-like sound), mono, faded in and out.
fn make_tone() -> Result<PcmSound, SoundError> {
    let rate = i64::from(SAMPLE_RATE_HZ);
    let count = rate * LENGTH_MS / 1_000;
    let cycle = rate / TONE_HZ; // samples in one cycle
    let half = cycle / 2;
    let fade = rate * FADE_MS / 1_000; // samples in the fade
    let samples = (0..count)
        .map(|i| {
            // Up from -PEAK to PEAK over the first half of the cycle, then down again.
            let t = i % cycle;
            let wave = if t < half {
                -PEAK + 2 * PEAK * t / half
            } else {
                PEAK - 2 * PEAK * (t - half) / half
            };
            // 0 at either end, rising to `fade` (full volume) in between.
            let gain = fade.min(i).min(count - 1 - i);
            i16::try_from(wave * gain / fade).unwrap_or(0)
        })
        .collect();
    PcmSound::new(samples, SAMPLE_RATE_HZ, 1)
}

/// Play the tone once on the user interface bus, and log when it's over.
fn beep(tone: &PcmSound) {
    let played = tone.play_then(AudioBus::Ui, false, |ended| match ended {
        Ok(()) => log!("sound: the beep is over\n"),
        Err(err) => log!("sound: the beep ended with {err}\n"),
    });
    // Dropping the handle doesn't stop the sound.
    if let Err(err) = played {
        log!("sound: couldn't beep: {err}\n");
    }
}

/// Loop the tone where the aircraft is now, fading with distance.
fn tone_at_aircraft(tone: &PcmSound) -> Result<PlayingSound, String> {
    let position = aircraft_local_position().ok_or("couldn't read the aircraft's position")?;
    let sound = tone
        .play(AudioBus::ExteriorEnvironment, true)
        .map_err(|err| err.to_string())?;
    // The sound starts at X-Plane's next sound update, so placing it now is in time.
    let placed = sound
        .set_position(position, [0.0; 3])
        .and_then(|()| sound.set_fade_distance(FADE_DISTANCE_M.0, FADE_DISTANCE_M.1));
    if let Err(err) = placed {
        log!("sound: couldn't place the tone: {err}\n");
    }
    Ok(sound)
}

/// The aircraft's position in local coordinates (metres), as the `f32`s a sound takes.
fn aircraft_local_position() -> Option<[f32; 3]> {
    let read = |name: &str| DataRefDouble::find(name).ok().map(|dataref| to_f32(dataref.get()));
    Some([
        read("sim/flightmodel/position/local_x")?,
        read("sim/flightmodel/position/local_y")?,
        read("sim/flightmodel/position/local_z")?,
    ])
}

/// Narrow a local coordinate to `f32` (see chapter 17): about a centimetre's precision.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the sound position"
)]
fn to_f32(metres: f64) -> f32 {
    metres as f32
}

impl Plugin for SoundPlugin {
    fn plugin_start(&mut self) {
        match make_tone() {
            Ok(tone) => self.tone = Some(tone),
            Err(err) => log!("sound: couldn't make the tone: {err}\n"),
        }
        if let Err(err) = self.create_menu() {
            log!("sound: couldn't create the menu: {err}\n");
        }
    }

    fn plugin_stop(&mut self) {
        self.stop_tone();
        self.menu = None;
        if let Some((plugins_menu, item)) = self.plugins_menu_item.take() {
            remove_item_from(plugins_menu, item);
        }
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
