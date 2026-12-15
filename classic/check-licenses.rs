// Also enforce the review for direct Cargo builds without the npm wrapper.
fn check_licenses() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    for path in [
        "scripts/check-classic-licenses.py", "classic/icons.js", "classic/licenses.json", "classic/check-licenses.rs",
        "scripts/check-artwork.py", "scripts/artwork-evidence.json", "LICENSE", "assets", "classic/src-tauri/icons",
        "package.json", "package-lock.json", "classic/src-tauri/vendor/glib",
        "classic/src-tauri/Cargo.lock", "classic/src-tauri/Cargo.toml",
        "classic/web/Cargo.lock", "classic/web/Cargo.toml",
    ] {
        println!("cargo:rerun-if-changed={}", root.join(path).display());
    }
    let python = if cfg!(windows) { "python" } else { "python3" };
    let status = std::process::Command::new(python)
        .arg(root.join("scripts/check-classic-licenses.py"))
        .status()
        .expect("Python 3.11+ für die Lizenzprüfung erforderlich");
    assert!(status.success(), "Lizenzprüfung Classic fehlgeschlagen");
}
