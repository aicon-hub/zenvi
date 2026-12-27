//! Writes the app's screens to PNG files without a display.
//!
//! Run it with `scripts/renders.sh`, which puts the files in `renders/` so a
//! claim about how a screen looks can be checked against an image in the tree.

fn main() {
    let dir = std::env::args().nth(1).unwrap_or_else(|| "renders".to_string());
    let width: usize = std::env::args().nth(2).and_then(|v| v.parse().ok()).unwrap_or(420);
    let height: usize = std::env::args().nth(3).and_then(|v| v.parse().ok()).unwrap_or(780);
    match zenvi_app::render::render_all(std::path::Path::new(&dir), width, height) {
        Ok(shots) => {
            for shot in shots {
                println!("{} {}x{} colours {}", shot.name, shot.width, shot.height, shot.colours);
            }
        }
        Err(e) => {
            eprintln!("could not write the renders: {e}");
            std::process::exit(1);
        }
    }
}
