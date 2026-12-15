include!("../check-licenses.rs");

fn main() {
    check_licenses();
    tauri_build::build()
}
