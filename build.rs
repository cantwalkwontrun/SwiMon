fn main() {
    println!("cargo:rerun-if-changed=assets/app.ico");
    winresource::WindowsResource::new()
        .set_icon("assets/app.ico")
        .set_language(0x0809)
        .set("FileDescription", "SwiMon")
        .set("InternalName", "SwiMon")
        .set("OriginalFilename", "SwiMon.exe")
        .set("ProductName", "SwiMon")
        .set(
            "LegalCopyright",
            "Copyright © 2026 SwiMon contributors; GPL-3.0-only",
        )
        .compile()
        .expect("Unable to embed the Windows application resources");
}
