//! Puts the icon, the version and the manifest (normal user rights) into `toneflip.exe`.

fn main() {
    println!("cargo:rerun-if-changed=../../assets/app.manifest");
    println!("cargo:rerun-if-changed=../../assets/icons/app/icon.ico");
    tauri_winres::WindowsResource::new()
        .set("ProductName", "Toneflip")
        .set("FileDescription", "Toneflip")
        .set_icon("../../assets/icons/app/icon.ico")
        .set_manifest_file("../../assets/app.manifest")
        .compile()
        .expect("the Windows resources could not be built");
}
