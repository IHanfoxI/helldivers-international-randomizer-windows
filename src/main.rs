#![windows_subsystem = "windows"]

mod gui;

use std::path::PathBuf;

/// Carpeta del ejecutable: la config y el registro de errores van al lado,
/// así el programa es portátil.
fn beside_exe(name: &str) -> PathBuf {
    let exe = std::env::current_exe().unwrap_or_default();
    exe.with_file_name(name)
}

fn main() {
    // Sin consola, un error al abrir no se vería en ninguna parte.
    std::panic::set_hook(Box::new(|info| {
        eprintln!("{info}");
        let _ = std::fs::write(beside_exe("randomizer_crash.log"), info.to_string());
    }));
    if let Err(e) = gui::run() {
        eprintln!("{e}");
        let _ = std::fs::write(beside_exe("randomizer_crash.log"), e.to_string());
        std::process::exit(1);
    }
}
