//! Tauri's build step, with the same manifest as the tray program: normal user rights only.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app.manifest");
    let windows = tauri_build::WindowsAttributes::new().app_manifest(include_str!("../../assets/app.manifest"));
    tauri_build::try_build(tauri_build::Attributes::new().windows_attributes(windows))
        .expect("the Tauri build step failed");
}
