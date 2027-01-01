fn main() {
    println!("cargo::rerun-if-changed=assets/synthorizon.ico");
    // Icon and version shown by Windows
    #[cfg(windows)]
    winresource::WindowsResource::new()
        .set_icon("assets/synthorizon.ico")
        .set("FileDescription", "Synthorizon")
        .set("ProductName", "Synthorizon")
        .set("LegalCopyright", "AxolotLP")
        .compile()
        .expect("the resources are valid");
}
