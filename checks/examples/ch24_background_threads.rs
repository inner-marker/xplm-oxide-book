// Chapter 24, Background Threads. No library example does this; it uses only `std` and a flight loop.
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
