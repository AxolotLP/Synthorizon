//! Everything special about Linux.

/// Last message when there is no window to show it in
pub fn fatal(text: &str) {
    eprintln!("Error: {text}");
}
