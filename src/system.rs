//! Everything special about macOS.

/// Last message when there is no window to show it in
pub fn fatal(text: &str) {
    eprintln!("Error: {text}");
    rfd::MessageDialog::new()
        .set_level(rfd::MessageLevel::Error)
        .set_title("Synthorizon")
        .set_description(text)
        .show();
}
