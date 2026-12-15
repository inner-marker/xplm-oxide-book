# Background Threads

Some jobs are too slow to do while X-Plane waits, such as reading a big file, searching a database, or talking to a server. This chapter shows how to do them on a thread of your own, and get the answer back safely. It walks through a plugin that looks up an airport's name in X-Plane's 383 MB airport file.

The chapter assumes you know Rust's basics, but not threads. It builds on [Flight Loops](./3_Flight_Loops.md) and [Plugin State and Messages](./7_Plugin_State_and_Messages.md). There's no matching example in the library, because this needs only Rust's standard library and a flight loop.

## Why a Thread?

X-Plane draws the picture many times a second. Each picture is a [frame](./Glossary.md#frame). At 60 frames a second, a frame has about 17 thousandths of a second (17 ms). X-Plane calls every plugin's [callbacks](./Glossary.md#callback) during the frame, one after another, on the [main thread](./Glossary.md#main-thread). Until a callback returns, X-Plane can't finish the frame.

So a slow callback freezes X-Plane. Reading through X-Plane's airport file, `apt.dat`, takes about half a second in a release build, and almost 4 seconds in a debug build. That was measured on a Mac, for an airport that isn't in the file. That's about 30 to 230 frames of frozen picture.

A [thread](./Glossary.md#thread) runs code alongside the main thread. A plugin can start one, give it the slow job, and carry on. X-Plane keeps drawing while the thread works.

## The Plan

**Only the main thread may use the SDK.** That rule shapes everything. The [SDK](./Glossary.md#sdk)'s functions aren't safe to call from other threads. So the job is split in two:

```text
 main thread (X-Plane, your callbacks)          worker thread (yours)
 ─────────────────────────────────────          ─────────────────────
 plugin_start:
   find apt.dat's path (SDK)
   make a channel and a stop flag
   start the worker  ──────────────────────▶   read apt.dat line by line
                                                (plain Rust only, no SDK)
 flight loop, once a second:                        │
   "any answer yet?"  (no, keep going)              │
   "any answer yet?"  ◀──── send the answer ────────┘
   log it (SDK), stop checking
 plugin_stop:
   set the stop flag, wait for the worker
```

- The **worker thread** does the slow part with plain Rust, with no SDK calls and no `log!`.
- A [channel](./Glossary.md#channel) carries its answer back. A channel is a one-way pipe between threads. One end sends values, and the other receives them.
- A **flight loop** on the main thread checks the channel now and then, without waiting. When the answer is there, it uses the SDK freely.

## The Code

```rust,no_run
use std::fs::File;
use std::io::{BufRead, BufReader};
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{self, Receiver, Sender, TryRecvError};
use std::thread::{self, JoinHandle};

use xplm_oxide::prelude::*;

/// The airport to look up.
const AIRPORT: &str = "KSEA";

/// Where X-Plane 12 keeps its airport file, inside the X-Plane folder.
const APT_DAT: [&str; 4] = ["Global Scenery", "Global Airports", "Earth nav data", "apt.dat"];

/// In `apt.dat`, an airport starts with a header row whose first number says what it is:
/// 1 a land airport, 16 a seaplane base, 17 a heliport.
const AIRPORT_ROWS: [&str; 3] = ["1", "16", "17"];

/// How often the flight loop checks for the answer, in seconds.
const CHECK_INTERVAL: f32 = 1.0;

/// What the worker thread sends back: the airport's name, or why it couldn't find it.
type Answer = Result<String, String>;

#[xplm_plugin(
    name = "Background Threads Plugin in Rust",
    signature = "com.example.background_threads",
    description = "Looks up an airport in apt.dat on a background thread.",
    new = ThreadsPlugin::new,
)]
pub struct ThreadsPlugin {
    /// The flight loop that checks for the answer.
    flight_loop: Option<FlightLoop>,
    /// Our end of the channel: the answer arrives here.
    answers: Option<Receiver<Answer>>,
    /// Set to `true` to ask the worker to stop early. The worker has a copy.
    stop: Arc<AtomicBool>,
    /// The worker thread, so `plugin_stop` can wait for it to finish.
    worker: Option<JoinHandle<()>>,
}

impl ThreadsPlugin {
    fn new() -> Self {
        Self {
            flight_loop: None,
            answers: None,
            stop: Arc::new(AtomicBool::new(false)),
            worker: None,
        }
    }

    /// Start the worker thread. Runs on the main thread.
    fn start_worker(&mut self) -> Result<(), String> {
        // Step 1: find the file here, on the main thread: the worker can't call the SDK.
        let mut path = PathBuf::from(FilePathUtilities::new().get_system_path());
        path.extend(APT_DAT);

        // Step 2: a channel. The worker gets the sender, we keep the receiver.
        let (sender, receiver) = mpsc::channel();

        // Step 3: the worker's copy of the stop flag.
        let stop = Arc::clone(&self.stop);

        // Step 4: start the thread. `move` gives the closure the path, sender and flag.
        let worker = thread::Builder::new()
            .name(String::from("airport search"))
            .spawn(move || search(&path, AIRPORT, &stop, &sender))
            .map_err(|err| format!("couldn't start the thread: {err}"))?;

        self.answers = Some(receiver);
        self.worker = Some(worker);
        Ok(())
    }

    /// Step 6: the flight loop, on the main thread, checks for the answer without waiting.
    fn check_for_answer(&mut self, _: f32, _: f32, _: i32) -> f32 {
        let Some(answers) = &self.answers else {
            return 0.0;
        };
        match answers.try_recv() {
            // Nothing yet: check again later.
            Err(TryRecvError::Empty) => return CHECK_INTERVAL,
            Ok(Ok(name)) => log!("threads: {AIRPORT} is {name}\n"),
            Ok(Err(reason)) => log!("threads: couldn't look up {AIRPORT}: {reason}\n"),
            // The worker ended without sending anything (it panicked).
            Err(TryRecvError::Disconnected) => log!("threads: the search stopped unexpectedly\n"),
        }
        // We have our answer: stop the flight loop.
        0.0
    }

    /// Step 7: ask the worker to stop, and wait for it.
    fn stop_worker(&mut self) {
        self.stop.store(true, Ordering::Relaxed);
        if let Some(worker) = self.worker.take()
            && worker.join().is_err()
        {
            log!("threads: the search thread panicked\n");
        }
        self.answers = None;
    }
}

/// Step 5: the worker's job. Runs on the worker thread, so it uses only plain Rust: no SDK
/// calls and no `log!`. It sends its answer back instead.
fn search(path: &Path, airport: &str, stop: &AtomicBool, answers: &Sender<Answer>) {
    let answer = find_airport(path, airport, stop);
    // If the plugin has stopped, nobody is listening any more, and that's fine.
    let _ = answers.send(answer);
}

/// Read `apt.dat` a line at a time, and return the name of `airport`.
fn find_airport(path: &Path, airport: &str, stop: &AtomicBool) -> Answer {
    let file = File::open(path).map_err(|err| format!("{}: {err}", path.display()))?;
    for line in BufReader::new(file).lines() {
        if stop.load(Ordering::Relaxed) {
            return Err(String::from("stopped"));
        }
        let line = line.map_err(|err| format!("couldn't read the file: {err}"))?;

        // A header row: row code, elevation, two unused numbers, airport code, then the name.
        let mut fields = line.split_whitespace();
        let is_header = fields.next().is_some_and(|code| AIRPORT_ROWS.contains(&code));
        if is_header && fields.nth(3) == Some(airport) {
            return Ok(fields.collect::<Vec<_>>().join(" "));
        }
    }
    Err(String::from("not in the file"))
}

impl Plugin for ThreadsPlugin {
    fn plugin_start(&mut self) {
        if let Err(err) = self.start_worker() {
            log!("threads: {err}\n");
            return;
        }
        match FlightLoop::create_plugin_fn::<Self>(
            FlightLoopPhase::AfterFlightModel,
            Self::check_for_answer,
        ) {
            Ok(flight_loop) => {
                flight_loop.schedule_seconds(CHECK_INTERVAL, true);
                self.flight_loop = Some(flight_loop);
            }
            Err(err) => log!("threads: couldn't create the flight loop: {err}\n"),
        }
    }

    fn plugin_stop(&mut self) {
        self.flight_loop = None;
        self.stop_worker();
    }

    fn plugin_enable(&mut self) {}
    fn plugin_disable(&mut self) {}
    fn plugin_receive_message(&mut self, _msg: PluginMessage) {}
}
```

In X-Plane, a second or so after it loads, [`Log.txt`](./Glossary.md#logtxt) shows:

```text
threads: KSEA is Seattle Tacoma Intl
```

## Walk-Through

The comments in the sample number the steps. Here they are one at a time.

### Step 1: Find the File on the Main Thread

```rust,ignore
let mut path = PathBuf::from(FilePathUtilities::new().get_system_path());
path.extend(APT_DAT);
```

The airport file is `Global Scenery/Global Airports/Earth nav data/apt.dat`, inside the X-Plane folder. Finding the X-Plane folder is an SDK call, so it happens here, before the thread starts. The thread only gets the finished path, a `PathBuf`.

**Do every SDK call the worker would need before starting it,** and pass the results in. Afterwards, the worker is on its own.

### Step 2: Make a Channel

```rust,ignore
let (sender, receiver) = mpsc::channel();
```

`mpsc::channel()` makes the two ends of a channel. The **sender** goes to the worker, and the **receiver** stays in the [plugin struct](./Glossary.md#plugin-struct) (`self.answers`). Rust works out from their later use that the channel carries an `Answer`, either `Ok(name)` or `Err(reason)`.

### Step 3: Make a Stop Flag

```rust,ignore
let stop = Arc::clone(&self.stop);
```

If X-Plane quits while the worker is still searching, the plugin needs a way to say "stop now". That's the stop flag, a `bool` both threads can see.

- **`AtomicBool`** is an [atomic](./Glossary.md#arc-and-atomics) `bool`, one that two threads can read and write at once, safely. `store(true, …)` sets it and `load(…)` reads it. `Ordering::Relaxed` is enough for a simple flag like this.
- **`Arc`** shares one value between threads. `Arc::clone` doesn't copy the flag. It makes a second handle to the same flag. The plugin struct keeps one, and the worker gets the other.

### Step 4: Start the Thread

```rust,ignore
let worker = thread::Builder::new()
    .name(String::from("airport search"))
    .spawn(move || search(&path, AIRPORT, &stop, &sender))
    .map_err(|err| format!("couldn't start the thread: {err}"))?;
```

`spawn` runs a [closure](./Glossary.md#closure) on a new thread. `move` hands the closure the things it uses (the path, the stop flag and the sender), so they belong to the thread from now on.

Use `thread::Builder` rather than `std::thread::spawn`. If the operating system can't make a thread, `thread::spawn` [panics](./Glossary.md#panic), while `Builder::spawn` returns an error you can log. The name shows up in debuggers and crash reports.

`spawn` returns a `JoinHandle`, kept in the plugin struct, so `plugin_stop` can wait for the thread (step 7).

### Step 5: The Worker's Job

```rust,ignore
for line in BufReader::new(file).lines() {
    if stop.load(Ordering::Relaxed) {
        return Err(String::from("stopped"));
    }
    // ...
}
```

`find_airport` reads the file a line at a time (`BufReader` reads it in large pieces behind the scenes, so it doesn't load all 383 MB at once). Each airport in `apt.dat` starts with a header row like this:

```text
1    433 0 0 KSEA Seattle Tacoma Intl
```

The first number is the row code (1 for an airport, 16 for a seaplane base, 17 for a heliport). Then come the elevation in feet, two unused numbers, the airport code and the name. When the code matches, the rest of the line is the name.

Before each line, the worker checks the stop flag, so it stops within a line of being asked.

`search` sends the answer down the channel. If the plugin has already stopped, nobody's listening and `send` fails. That's fine, so the sample ignores it (`let _ =`).

**The worker doesn't log.** `log!` writes to `Log.txt` through the SDK, which only the main thread may call. Errors go back down the channel as `Err(reason)`, and the main thread logs them.

### Step 6: Pick Up the Answer in a Flight Loop

```rust,ignore
match answers.try_recv() {
    // Nothing yet: check again later.
    Err(TryRecvError::Empty) => return CHECK_INTERVAL,
    Ok(Ok(name)) => log!("threads: {AIRPORT} is {name}\n"),
    // ...
}
```

The [flight loop](./Glossary.md#flight-loop) runs once a second on the main thread, and asks the channel for an answer with `try_recv`:

| `try_recv` returns | Means | The sample |
| --- | --- | --- |
| `Err(TryRecvError::Empty)` | No answer yet. | Checks again in a second. |
| `Ok(answer)` | The worker sent its answer. | Logs it, then stops the flight loop (returns `0.0`). |
| `Err(TryRecvError::Disconnected)` | The worker ended without sending anything, so it panicked. | Logs that. |

**Never use `recv` here.** `recv` waits until an answer arrives, so it would freeze X-Plane for the whole search. That's exactly what the thread is there to avoid. `try_recv` answers straight away.

The answer is an `Answer` inside a `Result`, hence `Ok(Ok(name))` and `Ok(Err(reason))`.

### Step 7: Stop Cleanly

```rust,ignore
self.stop.store(true, Ordering::Relaxed);
if let Some(worker) = self.worker.take()
    && worker.join().is_err()
{
    log!("threads: the search thread panicked\n");
}
```

<div class="warning">

A thread still running after `plugin_stop` crashes X-Plane, because X-Plane can unload the plugin and its code then goes away. Stop and `join` every thread in `plugin_stop`.

</div>

So `plugin_stop` makes sure the worker has finished:

1. It sets the stop flag, which the worker sees within a line.
2. `join` waits for the thread to end. Because of the flag, that's very quick. Without the flag, it could wait for the whole search.

`join` returns `Err` if the thread panicked.

## What a Worker Thread Must Not Do

- **Call the SDK, or anything that uses it.** That includes `log!`, [datarefs](./Glossary.md#dataref), [commands](./Glossary.md#command) and drawing. Do SDK work before the thread starts, or after its answer arrives.
- **Use the plugin struct.** It lives on the main thread. [`with_state`](./Glossary.md#with_state) on any other thread returns `StateError::NotLoaded`.
- **Hold `xplm-oxide`'s [handles](./Glossary.md#handle).** You don't have to remember this one. Handles such as `DataRefFloat` and `FlightLoop` aren't `Send`, so the compiler won't let you move one into a thread.
- **Run on after `plugin_stop`.** Give it a way to stop, and `join` it.

**A panic in a worker thread ends only that thread.** It doesn't reach X-Plane. But the work is lost, and the channel closes. The sample notices both (`Disconnected`, and `join` returning `Err`). Still write the worker without `unwrap` or `expect`, and send errors back instead.

## Variations

- **To report progress,** send more than one message. Make the channel carry an `enum`, such as `Progress(percent)` and `Done(result)`, and have the flight loop keep checking until `Done`.
- **For a long-lived worker,** start one thread in `plugin_start` and send it jobs through a second channel. When the plugin drops its sender, the worker's `recv` fails, which tells the worker to finish.
- **To write in the background,** collect values on the main thread, in a flight loop that reads datarefs. Send them to a worker that writes them to a file, so the disk never holds up a frame.

## What Hasn't Been Tried

The sample's search was run against X-Plane 12's `apt.dat` on macOS, outside X-Plane. The plugin itself has been compiled, but not run in X-Plane.
