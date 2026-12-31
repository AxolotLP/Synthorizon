//! Listens to the sound of the computer via PulseAudio/PipeWire. The library is only loaded at runtime.
use std::ffi::{CStr, c_char, c_int, c_void};
use std::ptr::{null, null_mut};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex};
use std::time::Duration;

use libloading::Library;

use crate::analysis::{Analyzer, RATE, State};

/// Stereo frames per step, about 11 ms
const STEP: usize = 512;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Source {
    /// Everything that is currently playing
    System,
    Microphone,
}

#[repr(C)]
struct SampleSpec {
    format: c_int,
    rate: u32,
    channels: u8,
}

#[repr(C)]
struct BufferAttr {
    maxlength: u32,
    tlength: u32,
    prebuf: u32,
    minreq: u32,
    fragsize: u32,
}

type New = unsafe extern "C" fn(
    *const c_char,
    *const c_char,
    c_int,
    *const c_char,
    *const c_char,
    *const SampleSpec,
    *const c_void,
    *const BufferAttr,
    *mut c_int,
) -> *mut c_void;
type Read = unsafe extern "C" fn(*mut c_void, *mut c_void, usize, *mut c_int) -> c_int;
type Free = unsafe extern "C" fn(*mut c_void);

struct Input {
    handle: *mut c_void,
    read: Read,
    free: Free,
    _lib: Library,
}

impl Input {
    fn open(source: Source) -> Option<Self> {
        const RECORD: c_int = 2;
        const FLOAT32LE: c_int = 5;
        let device: &CStr = match source {
            Source::System => c"@DEFAULT_MONITOR@",
            Source::Microphone => c"@DEFAULT_SOURCE@",
        };
        let spec = SampleSpec {
            format: FLOAT32LE,
            rate: RATE,
            channels: 2,
        };
        let attr = BufferAttr {
            maxlength: u32::MAX,
            tlength: u32::MAX,
            prebuf: u32::MAX,
            minreq: u32::MAX,
            fragsize: (STEP * 8) as u32, // small steps, so the picture keeps up with the sound
        };
        // SAFETY: signatures and structs match pulse/simple.h, and the library stays
        // loaded for as long as the function pointers are used.
        unsafe {
            let lib = Library::new("libpulse-simple.so.0").ok()?;
            let new = *lib.get::<New>(b"pa_simple_new\0").ok()?;
            let read = *lib.get::<Read>(b"pa_simple_read\0").ok()?;
            let free = *lib.get::<Free>(b"pa_simple_free\0").ok()?;
            let handle = new(
                null(),
                c"Synthorizon".as_ptr(),
                RECORD,
                device.as_ptr(),
                c"Visualization".as_ptr(),
                &raw const spec,
                null(),
                &raw const attr,
                null_mut(),
            );
            // Check before constructing: Drop must never free a null pointer
            (!handle.is_null()).then_some(Self {
                handle,
                read,
                free,
                _lib: lib,
            })
        }
    }

    /// Waits for new sound. false = the connection is gone
    fn read(&mut self, buf: &mut [[f32; 2]]) -> bool {
        // SAFETY: handle is valid, pointer and length belong together, any bits are a valid f32
        unsafe {
            (self.read)(
                self.handle,
                buf.as_mut_ptr().cast(),
                size_of_val(buf),
                null_mut(),
            ) >= 0
        }
    }
}

impl Drop for Input {
    fn drop(&mut self) {
        // SAFETY: handle is freed exactly once
        unsafe { (self.free)(self.handle) }
    }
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
                    // The user may have switched to other speakers: connect again after 5 s of silence
                    quiet = if buf.iter().all(|s| *s == [0.0; 2]) {
                        quiet + 1
                    } else {
                        0
                    };
                    if quiet > 5 * RATE as usize / STEP {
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
