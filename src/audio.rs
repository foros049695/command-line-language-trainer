use std::path::PathBuf;
use std::process::{Child, Command, Stdio};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioStatus {
    Stopped,
    Playing,
    Paused,
}

pub struct AudioPlayer {
    current_word: Option<String>,
    child: Option<Child>,
    status: AudioStatus,
    audio_dir: PathBuf,
}

impl AudioPlayer {
    pub fn new() -> Self {
        let audio_dir = dirs::data_local_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("clt")
            .join("audio");
        let _ = std::fs::create_dir_all(&audio_dir);

        Self {
            current_word: None,
            child: None,
            status: AudioStatus::Stopped,
            audio_dir,
        }
    }

    pub fn play_word(&mut self, word: &str) {
        self.stop();

        let clean_word = word.trim().to_lowercase();
        self.current_word = Some(clean_word.clone());

        let file_path = self.audio_dir.join(format!("{}.mp3", clean_word));

        // If file doesn't exist yet, attempt quick fallback fetch or generate
        if !file_path.exists() {
            let url = format!(
                "https://translate.google.com/translate_tts?ie=UTF-8&q={}&tl=en&client=tw-ob",
                clean_word
            );
            if let Ok(resp) = ureq::get(&url)
                .set("User-Agent", "Mozilla/5.0")
                .timeout(std::time::Duration::from_secs(3))
                .call()
            {
                let mut reader = resp.into_reader();
                if let Ok(mut file) = std::fs::File::create(&file_path) {
                    let _ = std::io::copy(&mut reader, &mut file);
                }
            }
        }

        // Spawn ffplay or fallback to spd-say
        if file_path.exists() {
            if let Ok(child) = Command::new("ffplay")
                .arg("-nodisp")
                .arg("-autoexit")
                .arg("-loglevel")
                .arg("quiet")
                .arg(&file_path)
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
            {
                self.child = Some(child);
                self.status = AudioStatus::Playing;
                return;
            }
        }

        // Fallback to speech dispatcher (spd-say)
        if let Ok(child) = Command::new("spd-say")
            .arg("-l")
            .arg("en")
            .arg(&clean_word)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn()
        {
            self.child = Some(child);
            self.status = AudioStatus::Playing;
        }
    }

    pub fn toggle_pause(&mut self) {
        self.poll_status();
        match self.status {
            AudioStatus::Playing => {
                if let Some(child) = &self.child {
                    let pid = child.id();
                    let _ = Command::new("kill").arg("-STOP").arg(pid.to_string()).output();
                    self.status = AudioStatus::Paused;
                }
            }
            AudioStatus::Paused => {
                if let Some(child) = &self.child {
                    let pid = child.id();
                    let _ = Command::new("kill").arg("-CONT").arg(pid.to_string()).output();
                    self.status = AudioStatus::Playing;
                }
            }
            AudioStatus::Stopped => {
                self.replay();
            }
        }
    }

    pub fn replay(&mut self) {
        if let Some(word) = self.current_word.clone() {
            self.play_word(&word);
        }
    }

    pub fn stop(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
        self.status = AudioStatus::Stopped;
    }

    pub fn poll_status(&mut self) {
        if let Some(child) = &mut self.child {
            match child.try_wait() {
                Ok(Some(_)) => {
                    self.child = None;
                    self.status = AudioStatus::Stopped;
                }
                Ok(None) => {
                    // Still running
                }
                Err(_) => {
                    self.child = None;
                    self.status = AudioStatus::Stopped;
                }
            }
        } else {
            self.status = AudioStatus::Stopped;
        }
    }

    pub fn status(&self) -> AudioStatus {
        self.status
    }

    pub fn status_text(&self) -> (&'static str, &'static str) {
        match self.status {
            AudioStatus::Playing => ("🔊 Tocando...", "(p: Pausar | r: Repetir)"),
            AudioStatus::Paused => ("⏸ Pausado", "(p: Continuar | r: Repetir)"),
            AudioStatus::Stopped => ("🔈 Pronúncia Pronta", "(r: Ouvir / Repetir)"),
        }
    }
}
