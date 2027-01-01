//! Listens to the sound of the computer.
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use crate::analysis::{Analyzer, RATE, State};

#[cfg_attr(target_os = "linux", path = "input_linux.rs")]
#[cfg_attr(not(target_os = "linux"), path = "input_other.rs")]
mod input;
use input::Input;

/// Stereo frames per step, about 11 ms
const STEP: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// Everything that is currently playing
    System,
    Microphone,
}

/// Analyzes the sound in the background until dropped
pub struct Listener {
    stop: Arc<AtomicBool>,
}

impl Listener {
    pub fn start(source: Source, state: Arc<Mutex<State>>) -> Self {
        let stop = Arc::new(AtomicBool::new(false));
        let stopped = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut analyzer = Analyzer::default();
            let mut buf = [[0f32; 2]; STEP];
            while !stopped.load(Relaxed) {
                let Some(mut input) = Input::open(source) else {
                    state.lock().unwrap().connected = false;
                    std::thread::sleep(Duration::from_secs(1));
                    continue;
                };
                let mut quiet = 0;
                while input.read(&mut buf) && !stopped.load(Relaxed) {
                    let mut new = analyzer.push(&buf);
                    new.connected = true;
                    *state.lock().unwrap() = new;
                    if buf.iter().any(|s| *s != [0.0; 2]) {
                        quiet = 0;
                        continue;
                    }
                    // Once per second of silence: connect again if the sound now goes somewhere else
                    quiet += 1;
                    let second = RATE as usize / STEP;
                    let silence = Duration::from_secs((quiet / second) as u64);
                    if quiet % second == 0 && input.outdated(silence) {
                        break;
                    }
                }
            }
        });
        Self { stop }
    }
}

impl Drop for Listener {
    fn drop(&mut self) {
        // Do not wait: without sound the thread may be stuck reading for a while
        self.stop.store(true, Relaxed);
    }
}
