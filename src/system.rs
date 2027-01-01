//! Everything that works differently on Linux, Windows and macOS.

/// Windows gives programs with a window no console. Use the one we were started from, if any
pub fn use_console() {
    #[cfg(windows)]
    // SAFETY: no pointers involved, failing is fine
    unsafe {
        use windows_sys::Win32::System::Console::{ATTACH_PARENT_PROCESS, AttachConsole};
        AttachConsole(ATTACH_PARENT_PROCESS);
    }
}

/// Last message when there is no window to show it in
pub fn fatal(text: &str) {
    eprintln!("Error: {text}");
    #[cfg(not(target_os = "linux"))]
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Synthorizon")
        .set_description(text)
        .show();
}
