use std::collections::HashMap;
use std::path::PathBuf;

#[derive(Clone)]
pub struct ChatMessage {
    pub from: String,
    pub text: String,
}

#[derive(Clone)]
pub struct SharedFile {
    pub name: String,
    pub ticket: String,
    pub status: String,
    pub progress: Option<f64>, // 0.0 to 1.0
}

pub struct App {
    pub input: String,
    pub messages: Vec<ChatMessage>,
    pub status: Vec<String>,
    pub our_name: String,
    pub our_id: String,
    pub ticket: String,
    pub input_mode: InputMode,
    pub names: HashMap<String, String>,
    pub ui_mode: UIMode,
    pub files: Vec<SharedFile>,
}

#[derive(PartialEq)]
pub enum InputMode {
    Normal,
    Editing,
}

#[derive(PartialEq)]
pub enum UIMode {
    Connecting,
    Chatting,
}

impl App {
    pub fn new(our_name: String) -> Self {
        Self {
            input: String::new(),
            messages: Vec::new(),
            status: vec!["Connecting...".to_string()],
            our_name,
            our_id: "unknown".to_string(),
            ticket: "unknown".to_string(),
            input_mode: InputMode::Normal,
            names: HashMap::new(),
            ui_mode: UIMode::Connecting,
            files: Vec::new(),
        }
    }

    pub fn add_message(&mut self, from: String, text: String) {
        self.messages.push(ChatMessage { from, text });
    }

    pub fn add_status(&mut self, status: String) {
        self.status.push(status);
    }

    pub fn submit_message(&mut self) -> Option<String> {
        if self.input.is_empty() {
            return None;
        }
        let msg = self.input.drain(..).collect();
        Some(msg)
    }

    pub fn add_file(&mut self, name: String, ticket: String) {
        self.files.push(SharedFile {
            name,
            ticket,
            status: "Available".to_string(),
            progress: None,
        });
    }

    pub fn update_file_progress(&mut self, index: usize, progress: f64) {
        if let Some(file) = self.files.get_mut(index) {
            file.progress = Some(progress);
            if progress >= 1.0 {
                file.status = "Downloaded".to_string();
            } else {
                file.status = format!("Downloading {}%", (progress * 100.0) as u32);
            }
        }
    }
}

pub enum UIEvent {
    NewMessage { from: String, text: String },
    NameUpdate { id: String, name: String },
    StatusUpdate(String),
    Connected { id: String, ticket: String },
    ConnectedToTopic,
    FileShared { name: String, ticket: String, download_path: Option<PathBuf> },
    FileDownloadProgress { index: usize, progress: f64 },
}
