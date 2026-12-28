//! Tocar un WAV con lo que ya trae el sistema, sin sumar una biblioteca de
//! audio. Una muestra nueva corta la anterior.

#[cfg(windows)]
mod system {
    use windows_sys::Win32::Media::Audio::{PlaySoundW, SND_ASYNC, SND_MEMORY, SND_NODEFAULT};

    /// Windows lee el WAV de esta memoria mientras suena.
    #[derive(Default)]
    pub struct Player(Vec<u8>);

    impl Player {
        pub fn play(&mut self, wav: Vec<u8>) -> bool {
            self.stop();
            self.0 = wav;
            let flags = SND_ASYNC | SND_MEMORY | SND_NODEFAULT;
            // SAFETY: con SND_MEMORY el puntero es al WAV, que vive hasta el
            // próximo `stop`.
            unsafe { PlaySoundW(self.0.as_ptr().cast(), std::ptr::null_mut(), flags) != 0 }
        }

        pub fn stop(&mut self) {
            // SAFETY: un nombre nulo solo detiene lo que suena.
            unsafe { PlaySoundW(std::ptr::null(), std::ptr::null_mut(), 0) };
        }
    }
}

#[cfg(not(windows))]
mod system {
    use std::process::{Child, Command, Stdio};

    #[derive(Default)]
    pub struct Player(Option<Child>);

    impl Player {
        /// `paplay` va primero: sirve con PulseAudio y con PipeWire.
        pub fn play(&mut self, wav: Vec<u8>) -> bool {
            self.stop();
            let file = file();
            if std::fs::write(&file, wav).is_err() {
                return false;
            }
            self.0 = ["paplay", "pw-play", "aplay"].iter().find_map(|player| {
                let mut run = Command::new(player);
                run.arg(&file).stdin(Stdio::null()).stdout(Stdio::null()).stderr(Stdio::null());
                run.spawn().ok()
            });
            self.0.is_some()
        }

        pub fn stop(&mut self) {
            if let Some(mut child) = self.0.take() {
                let _ = child.kill();
                let _ = child.wait();
                let _ = std::fs::remove_file(file());
            }
        }
    }

    fn file() -> std::path::PathBuf {
        std::env::temp_dir().join(format!("hdi-randomizer-{}.wav", std::process::id()))
    }
}

pub use system::Player;

impl Drop for Player {
    fn drop(&mut self) {
        self.stop();
    }
}
