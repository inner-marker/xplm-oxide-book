# Sound

A plugin can play its own sounds through X-Plane's sound system (FMOD). Examples are a click in the cockpit, a voice on the radio, or a noise outside that gets quieter as you move away from it. You hand X-Plane the samples. It plays them, mixes them with its own sounds, and can place them in 3D.

All of this works on any X-Plane 12. The library's matching example is [`ex17_jumping_giant`](https://github.com/inner-marker/xplm-oxide/blob/master/examples/ex17_jumping_giant.rs), a giant whose landings thud from its feet.

## The Code

This plugin makes a tone in code, so it needs no sound file:

```rust,no_run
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

/// The aircraft's position in local coordinates (meters), as the `f32`s a sound takes.
fn aircraft_local_position() -> Option<[f32; 3]> {
    let read = |name: &str| DataRefDouble::find(name).ok().map(|dataref| to_f32(dataref.get()));
    Some([
        read("sim/flightmodel/position/local_x")?,
        read("sim/flightmodel/position/local_y")?,
        read("sim/flightmodel/position/local_z")?,
    ])
}

/// Narrow a local coordinate to `f32` (see chapter 17): about a centimeter's precision.
#[expect(
    clippy::as_conversions,
    clippy::cast_possible_truncation,
    reason = "deliberately narrowing f64 to f32 for the sound position"
)]
fn to_f32(meters: f64) -> f32 {
    meters as f32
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
```

**Plugins → Sound** has three items:

- **Beep** plays the tone once, the same wherever you look. [`Log.txt`](./Glossary.md#logtxt) says when it's over.
- **Start tone here** plays the tone over and over, at the aircraft's position. Switch to an outside view and move the camera away, and it fades with distance.
- **Stop tone** stops it.

## Sounds Are Samples

```rust,ignore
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
```

A `PcmSound` holds a sound as 16-bit samples, the form X-Plane plays. They're numbers from −32 768 to 32 767, `sample_rate_hz` of them a second. `PcmSound::new(samples, sample_rate_hz, channels)` takes them as a `Vec<i16>`, with 1 channel (mono) or 2 (stereo, interleaved left, right, left, …). It returns `SoundError::BadFormat` for a rate of 0, another channel count, or a stereo sound with an odd number of samples.

**Use mono for a sound placed in 3D.** X-Plane spreads a mono sound between the speakers by where it is. A stereo one is already spread.

The sample makes a triangle wave with integer arithmetic, so it needs no conversion from a float, and fades it in and out over 10 ms. A sound that starts or stops at full volume clicks.

`PcmSound` is cheap to clone and to play many times, because the samples are shared, not copied. The sample makes the tone once, in `plugin_start`, and plays it from the menu.

### From a Sound File

A plugin's own sound files go in its `assets/` folder, installed with it (see [the appendix](./Appendix_Building_and_Shipping.md#assets)). `plugin_folder()` gives the plugin's folder. The plugin reads the file itself, so a full path is fine:

```rust,ignore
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
```

`PcmSound::from_wav(bytes)` reads a WAV file's bytes and converts them to 16 bits. It reads 8-, 16-, 24- or 32-bit integer samples, or 32-bit float, mono or stereo. A compressed WAV, or more than two channels, is `SoundError::BadFormat`, saying what it found.

### MP3, Ogg and FLAC

Three more functions read compressed files. Each needs its own Cargo [feature](./Glossary.md#cargo-feature), off by default:

| Format | Function | Feature |
| --- | --- | --- |
| WAV | `PcmSound::from_wav` | none, always there |
| MP3 | `PcmSound::from_mp3` | `mp3` |
| Ogg Vorbis | `PcmSound::from_ogg` | `ogg` |
| FLAC | `PcmSound::from_flac` | `flac` |

They work on any X-Plane 12. Turn on the ones you need in `Cargo.toml`. The default features stay on:

```toml
[dependencies]
xplm-oxide = { version = "0.2", features = ["ogg"] }
```

The files are decoded by [symphonia](https://crates.io/crates/symphonia) 0.6, written in Rust, under the MPL-2.0 license. Each feature builds only its own decoder, so a plugin that reads Ogg files doesn't carry an MP3 decoder.

Loading one looks like loading a WAV file:

```rust,ignore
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
```

**Each function reads its own format only.** `from_mp3` refuses a FLAC file, even with both features on, and `from_ogg` reads Vorbis, not Opus. The sound must be mono or stereo. Anything else is `SoundError::BadFormat`, with the reason: the wrong format, more than two channels, a sample rate or channel count that changes partway through, or a damaged or cut-off file. A damaged packet inside an otherwise good file is skipped without a word, so you may hear a glitch instead of getting an error.

MP3 and Ogg encoders add a little silence at the start and end of a file. It's trimmed, so a sound starts on time.

**A file is decoded whole when it's loaded.** It takes as much memory as the same sound as a WAV file, about 10 MB a minute of stereo at 44.1 kHz. A compressed file is smaller on disk, not in memory. So load sounds once, at start-up, as the sample does with its tone, and keep the `PcmSound`. Use mono for sounds placed in 3D: it's half the size, and it's what X-Plane spreads between the speakers by where the sound is (see [above](#sounds-are-samples)).

## Playing

```rust,ignore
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
```

| Method | Does |
| --- | --- |
| `play(bus, looping)` | Plays the sound once, or over and over until stopped (`looping`). Returns a `PlayingSound`. |
| `play_then(bus, looping, closure)` | The same, and runs the [closure](./Glossary.md#closure) once when the sound ends, with how it ended. That's `Ok(())` when it finished or was stopped, or `Err(SoundError::Fmod(code))`. |

Both return `SoundError::PlayFailed` if X-Plane didn't start the sound.

The `AudioBus` says where the sound belongs, which decides how X-Plane mixes it with its own sounds:

| `AudioBus` | For |
| --- | --- |
| `Interior` | Sounds inside the aircraft. |
| `ExteriorAircraft` | The aircraft's own sounds, outside. |
| `ExteriorEnvironment` | The world around the aircraft. |
| `ExteriorUnprocessed` | Outside, without X-Plane's processing. |
| `Ui` | The user interface. |
| `RadioCom1`, `RadioCom2`, `RadioPilot`, `RadioCopilot` | Speech on the radios. These may go to a headset, if the user picked one. |
| `Ground` | The ground crew. |
| `Master` | Everything. Not normally used directly. |

## Placing and Changing a Playing Sound

```rust,ignore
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
```

X-Plane starts a sound at its next sound update, usually the next [frame](./Glossary.md#frame), so a sound placed straight after `play` is placed before it's heard.

`PlayingSound`'s methods all return `Result<(), SoundError>`:

| Method | Does |
| --- | --- |
| `set_position(position, velocity)` | Places the sound in [local coordinates](./Glossary.md#local-coordinates), in meters. `velocity`, in meters per second, gives the Doppler effect. |
| `set_fade_distance(min_m, max_m)` | Full volume within `min_m` meters, fading out toward `max_m` meters. |
| `set_cone(inside_degrees, outside_degrees, outside_volume, orientation)` | Points the sound. Full volume within `inside_degrees` of `orientation`, and `outside_volume` beyond `outside_degrees`. |
| `make_2d()` | Makes a 3D sound plain again. |
| `set_volume(volume)` | 0 to 1 is normal, and above 1 amplifies. |
| `set_pitch(pitch_hz)` | A sample rate, in Hz. The sound's own rate is normal pitch, and twice it is an octave up. |
| `stop()` | Stops the sound, and runs `play_then`'s closure. Takes the [handle](./Glossary.md#handle), which is no use after. |
| `is_playing()` | Whether it's still playing (a `bool`). |

Setting a position, fade distance or cone makes the sound 3D.

The sample's tone stays where it started, because local coordinates are fixed to the ground, not to the aircraft. To follow something that moves, set the position again every frame from a [flight loop](./Glossary.md#flight-loop). X-Plane sometimes moves the local origin on a long flight. `ex17_jumping_giant` keeps its giant's latitude, longitude and elevation, and converts them every frame.

Changing more of a playing sound:

```rust,ignore
/// Twice the chime's sample rate.
const CHIME_OCTAVE_UP_HZ: f32 = 44_100.0;

/// Half as loud, an octave up, and pointing north.
fn change(sound: &PlayingSound) -> Result<(), SoundError> {
    sound.set_volume(0.5)?;
    // The pitch is a sample rate: the chime's own (22 050 Hz) is normal, twice it an octave up.
    sound.set_pitch(CHIME_OCTAVE_UP_HZ)?;
    // Full volume within 30° of north (-Z), a quarter beyond 90°.
    sound.set_cone(30.0, 90.0, 0.25, [0.0, 0.0, -1.0])?;
    Ok(())
}
```

## When a Sound Ends

**Dropping a `PlayingSound` doesn't stop the sound.** It's only a handle for controlling it. `beep` lets it go at once, and the beep plays on. The library keeps the samples alive until X-Plane says the sound is over.

A sound ends when it finishes, when it's stopped, or when X-Plane rebuilds its sound system (when an aircraft reloads, for one). After that, every method on its handle returns `SoundError::Finished` without calling X-Plane. A handle kept too long is safe, but useless:

```rust,ignore
/// Back to a plain sound, the same in every direction and at every distance.
fn flatten(sound: &PlayingSound) {
    match sound.make_2d() {
        Ok(()) => {}
        // The sound is over (or X-Plane rebuilt its sound system): the handle is no use now.
        Err(SoundError::Finished) => log!("sound: already over\n"),
        Err(err) => log!("sound: {err}\n"),
    }
}
```

A plugin that keeps handles can drop the finished ones:

```rust,ignore
/// Keep the plugin's sounds (`PlayingSound`s) only while they play.
fn forget_finished(sounds: &mut Vec<PlayingSound>) {
    sounds.retain(PlayingSound::is_playing);
}
```

**A looping sound plays until it's stopped,** so the sample stops its tone in `plugin_stop`, and doesn't leave it to outlive the plugin.

`play_then`'s closure runs when the sound ends, either later, called by X-Plane, or during your own call to `stop`. To reach the [plugin struct](./Glossary.md#plugin-struct) it must go through [`with_state`](./Glossary.md#with_state), and handle `StateError::Busy` (see [Plugin State and Messages](./7_Plugin_State_and_Messages.md#reaching-the-plugin-struct)). The sample's closure only logs.

## What Isn't Wrapped

Every sound call must be made on the [main thread](./Glossary.md#main-thread).

The [SDK](./Glossary.md#sdk) also gives raw FMOD pointers (`XPLMGetFMODStudio`, `XPLMGetFMODChannelGroup`), to use FMOD directly. They need FMOD's own headers and SDK, which aren't part of X-Plane's, so the library doesn't wrap them.

## What Hasn't Been Tried

`ex17_jumping_giant` and the library's test bench have been run in X-Plane 12 on macOS. A WAV file loads, plays on the UI bus and in 3D with a fade distance, and the completion closure runs once, after finishing or stopping. The test bench also loads and plays an MP3, an Ogg Vorbis and a FLAC file. This chapter's sample and fragments have been compiled, not run. The tone, the looping and the cone haven't been heard.
