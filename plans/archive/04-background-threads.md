# 04: Background Threads chapter and the "Additional Topics" part

**Status:** done (2026-12-14).

The section "Doing slow work on another thread" in chapter 7 grows into a chapter of its own, with a step-by-step walk-through in plain words. It's the first chapter of a new part, "Additional Topics".

## Decisions (2026-12-14)

1. **Placement:** a new part, "Additional Topics", after The Simulation and before the Glossary. The chapter is `24_Background_Threads.md`, so the chapters planned in [plan 02](../02-cover-the-rest-of-the-crate.md) keep their numbers (10 to 23). Until those exist, `SUMMARY.md` shows Additional Topics straight after Core.
2. **Chapter 7** keeps a short pointer: the SDK is main-thread only, slow work goes on a thread, and a link to the new chapter.
3. **Walk-through:** search X-Plane's airport file, `apt.dat`, for an airport's name, using only `std`.

Plan 02 called the next three group plans "04", "05" and "06". This plan takes 04, so they become 05, 06 and 07; plan 02's progress list is updated to match.

## The chapter (`24_Background_Threads.md`)

**Audience:** knows Rust basics (chapters 2 to 7), but maybe not threads or channels. Each new Rust idea (thread, channel, `Arc`, `AtomicBool`, `move`) is explained in a sentence where it's first used, and the thread terms go in the glossary.

**Sample (`ch24_background_threads`):** when the plugin starts, it looks up a fixed airport code (`KSEA`) in `Global Scenery/Global Airports/Earth nav data/apt.dat` (about 380 MB in X-Plane 12) on a background thread. A flight loop checks once a second for the answer and logs it ("KSEA is Seattle Tacoma Intl"). `plugin_stop` asks the thread to stop and waits for it. No library example does this; it uses only `std` and chapter 3's flight loop.

**Sections:**

1. **Why a thread.** X-Plane draws a frame every few hundredths of a second, and runs every plugin callback in that frame, on the main thread. Reading a 380 MB file takes far longer (measured on a scratch build before writing, not guessed), so X-Plane would freeze. A thread runs alongside X-Plane instead.
2. **The plan, in pictures and words:** the main thread starts a worker; the worker does the slow part with plain Rust; it sends the answer through a channel; a flight loop on the main thread picks it up and uses the SDK. A small diagram (text, in a code block).
3. **Walk-through, one step at a time,** each with its bit of the sample:
   1. Find the file on the main thread (`FilePathUtilities::get_system_path`), because the worker can't call the SDK.
   2. Make the channel (`mpsc::channel`): a sender for the worker, a receiver for the plugin struct.
   3. Make the stop flag (`Arc<AtomicBool>`), so `plugin_stop` can ask the worker to finish early.
   4. Start the thread (`std::thread::spawn` with a `move` closure), keeping its `JoinHandle`.
   5. The worker's job: read the file line by line, find the airport's header row (row codes 1, 16 and 17: land airport, seaplane base, heliport), check the stop flag as it goes, and send back `Ok(name)` or `Err(reason)`. No `log!` here (see below).
   6. Pick up the answer in a flight loop with `try_recv` (never `recv`, which waits and freezes X-Plane), log it, and stop the flight loop.
   7. Stop cleanly in `plugin_stop`: set the flag, then `join` the thread, so it can't outlive the plugin.
4. **What a background thread must not do:**
   - call the SDK or anything that uses it, including `log!` (it writes to `Log.txt` with `XPLMDebugString`, which is main-thread only). Send messages back instead;
   - touch the plugin struct (`with_state` gives `StateError::NotLoaded` there);
   - hold handles: they aren't `Send`, so the compiler refuses.
5. **Panics in the thread:** they don't cross into X-Plane, but the work is lost; `join` returns `Err` and the channel closes (`TryRecvError::Disconnected`), which the flight loop reports. Still no `unwrap`.
6. **Variations, briefly:** sending progress as well as the result (an enum); a long-lived worker fed jobs through a second channel; writing a file in the background.

**Glossary:** Thread, Channel, Background thread (worker), `Arc` and atomics (one entry, Rust terms), Frame (X-Plane terms).

## Chapter 7

The section "Doing slow work on another thread" becomes two or three sentences and a link to the new chapter. The bullet "Call the SDK only from the main thread" links to the new chapter. The fragments in `ch7_fragments.rs` that only that section used move to `ch24_fragments.rs`, if the new chapter still needs them; otherwise they're removed.

## Checks

- `checks/examples/ch24_background_threads.rs` (and `ch24_fragments.rs` if needed), clippy with `-D warnings`.
- The worker's search timed in a scratch binary outside both repositories against a real `apt.dat`, to back the "why" numbers. Only the size and time go in the book, not any path.
- The usual: `mdbook build` without warnings, sample identical to its check file, link check, personal-info scan.

## Not checked in-sim

The sample is compiled, not run in X-Plane. The chapter says so.

## Progress

- [x] Plan approved (2026-12-14)
- [x] Chapter 24 and the "Additional Topics" part heading (2026-12-14): `ch24_background_threads`; glossary: Arc and atomics, Channel, Frame, Thread. The search was timed in a scratch crate against X-Plane 12's `apt.dat` (383 MB, macOS, file cached): KSEA in 0.08 s release / 0.6 s debug; a code not in the file 0.55 s / 3.9 s
- [x] Chapter 7 section shortened; its thread fragment removed from `ch7_fragments.rs`
- [x] Plan 02 progress list renumbered (groups 05 to 07)
