# 10: Compressed Sounds (library plan 35)

**Status:** done 2026-12-17. Written on `dev` 2026-12-16; xplm-oxide 0.2.0, released 2026-12-17, has these functions, so it merges to `main` with [plan 11](11-xplm-oxide-0-2.md).

The library added `PcmSound::from_mp3`, `from_ogg` and `from_flac` in its plan 35 (`../xplm-oxide/docs/sub-plans/archive/35-compressed-audio.md`, done 2026-12-16, in-sim checklist passed on X-Plane 12.4.4-r2, macOS). They're behind the new `mp3`, `ogg` and `flac` features, off by default. They aren't on crates.io yet: the CHANGELOG lists them under "Unreleased".

Everything below is checked against `src/wrappers/xplmwrap_sound.rs` and `src/wrappers/xplmwrap_sound/compressed.rs` before it's written.

## Changes

### 21: Sound

- "From a WAV file" becomes "From a Sound File" (WAV, MP3, Ogg Vorbis, FLAC). The `from_wav` paragraph stays. Its last sentence ("Other formats (MP3, Ogg) aren't read, so convert them to WAV first") goes.
- A table: format, function, Cargo feature. WAV always; MP3 `mp3`, Ogg Vorbis `ogg`, FLAC `flac`, all off by default. Any X-Plane 12.
- How to turn one on: `xplm-oxide = { version = "0.2", features = ["ogg"] }` (was `"0.1"` when written; plan 11 changed it) (default features stay on). The decoders are [symphonia](https://crates.io/crates/symphonia) 0.6, pure Rust, MPL-2.0, and each feature builds only its own decoder.
- A compiled fragment, `load_wind`: reads `assets/wind.ogg` with `from_ogg`, the same shape as `load_chime`.
- What each reads: its own format only (`from_mp3` refuses a FLAC file even with both features on; Ogg means Vorbis, not Opus), mono or stereo. `SoundError::BadFormat` with a reason for the wrong format, more than two channels, a sample rate or channel count that changes partway, or a damaged or cut-off file. Damaged packets inside an otherwise good file are skipped without a word. (`SoundError::TooLong` isn't mentioned: the chapter doesn't cover it for `new` either.)
- The silence MP3 and Ogg encoders add at the start and end is trimmed, so sounds start on time.
- **Memory:** a file is decoded whole when it's loaded, about 10 MB a minute of stereo at 44.1 kHz. Load sounds once, at start-up (as the chapter's sample does with its tone), and use mono for sounds placed in 3D (already said above, linked).
- "What Hasn't Been Tried": the library's test bench has loaded and played an MP3, an Ogg and a FLAC tone in X-Plane 12 on macOS.

### Checks crate

- `checks/Cargo.toml`: features `mp3`, `ogg`, `flac` passing through to `xplm-oxide`, as `imgui` does. `cargo clippy --examples --all-features` picks them up.
- A new example, `checks/examples/ch21_compressed_fragments.rs`, with `required-features = ["ogg"]`, holding `load_wind`.

### Introduction

- One bullet next to `imgui` in "What `xplm-oxide` Gives You", linking to chapter 21.

## Decisions (2026-12-16)

1. **Write now, merge later.** The work is written on `dev` and merged to `main` (which publishes) only after the xplm-oxide release that has these functions, so the book never describes what readers can't get from crates.io.
2. **Chapter 21 and the Introduction** mention the features. The Appendix doesn't.
3. **The fragment loads an Ogg file** (`wind.ogg`).
