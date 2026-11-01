use std::{env, fs, path::PathBuf};

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app-icon/it-organizer.ico");
    // build.rs runs on the host; inspect the target to support cargo-xwin too.
    if env::var("CARGO_CFG_TARGET_OS").as_deref() != Ok("windows") {
        return;
    }
    // Keep the manifest's normal absolute path. canonicalize() would introduce
    // a Windows verbatim prefix that rc.exe does not need for this quoted path.
    let icon = PathBuf::from(env::var_os("CARGO_MANIFEST_DIR").unwrap())
        .join("../../assets/app-icon/it-organizer.ico");
    assert!(icon.is_file(), "Native product icon is required");
    let resource = PathBuf::from(env::var_os("OUT_DIR").unwrap()).join("it-organizer.rc");
    let path = icon.to_string_lossy().replace('\\', "/");
    fs::write(&resource, format!("1 ICON \"{path}\"\n")).expect("Write product icon resource");
    embed_resource::compile_for(&resource, ["it-organizer-native"], embed_resource::NONE)
        .manifest_required()
        .expect("Compile Windows product icon; install rc.exe or llvm-rc");
}
