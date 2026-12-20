use std::{fs, path::Path};

fn main() {
    // Tauri's Windows resource compiler requires an .ico file. Generate a
    // small valid fallback icon when the project has not supplied branded art.
    let icon_dir = Path::new("icons");
    fs::create_dir_all(icon_dir).expect("create Tauri icon directory");
    let icon_path = icon_dir.join("icon.ico");
    if !icon_path.exists() {
        // ICO header + one 1x1, 32-bit BGRA bitmap (XOR + AND masks).
        let bytes: [u8; 70] = [
            0, 0, 1, 0, 1, 0,
            1, 1, 0, 0, 1, 0, 32, 0, 48, 0, 0, 0, 22, 0, 0, 0,
            40, 0, 0, 0, 1, 0, 0, 0, 2, 0, 0, 0, 1, 0, 32, 0,
            0, 0, 0, 0, 4, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
            0, 0, 0, 0, 0, 0, 0, 0,
            45, 133, 255, 255, 0, 0, 0, 0
        ];
        fs::write(icon_path, bytes).expect("write fallback Windows icon");
    }
    tauri_build::build()
}
