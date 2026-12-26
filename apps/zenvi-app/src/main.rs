// Desktop entry point. Android loads the library through its activity instead,
// so this binary is not built for Android.
#[cfg(not(target_os = "android"))]
fn main() -> eframe::Result<()> {
    zenvi_app::run_desktop()
}

#[cfg(target_os = "android")]
fn main() {}
