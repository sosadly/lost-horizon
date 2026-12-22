//! Windows resources for the client and the stack required by the guest runtime.
#[path = "../../packaging/windows/exe.rs"]
mod windows_exe;

fn main() {
    println!("cargo:rustc-check-cfg=cfg(lost_horizon_icon)");
    println!("cargo:rerun-if-env-changed=LOST_HORIZON_ICON_DIR");
    let Some(directory) = std::env::var_os("LOST_HORIZON_ICON_DIR") else {
        return windows_exe::resources("horizon-official");
    };
    if std::env::var("TARGET").as_deref() != Ok("x86_64-pc-windows-msvc") {
        return windows_exe::resources("horizon-official");
    }
    let directory = std::path::PathBuf::from(directory);
    let icon = directory.join("LostHorizon.ico");
    let png = directory.join("32.png");
    println!("cargo:rerun-if-changed={}", icon.display());
    println!("cargo:rerun-if-changed={}", png.display());
    println!("cargo:rerun-if-env-changed=RC_PATH");
    println!("cargo:rustc-cfg=lost_horizon_icon");
    for arg in windows_exe::executable_link::arguments("windows", "msvc") {
        println!("cargo:rustc-link-arg-bin=horizon-official={arg}");
    }
    winresource::WindowsResource::new()
        .set("ProductName", "LOST HORIZON")
        .set("FileDescription", "LOST HORIZON")
        .set_icon(&icon.to_string_lossy().replace('\\', "/"))
        .compile()
        .expect("embedding the LOST HORIZON Windows icon");
}
