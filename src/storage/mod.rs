use std::path::PathBuf;
use directories::ProjectDirs;
use anyhow::Result;
use rmp_serde::{encode::write, decode::from_read};
use serde::{Serialize, de::DeserializeOwned};
use std::fs::{self, File};
use std::io::{BufReader, BufWriter};
use crate::session::Session;

pub struct Storage {
    data_dir: PathBuf,
    sessions_file: PathBuf,
}

impl Storage {
    pub fn new() -> Result<Self> {
        let proj_dirs = ProjectDirs::from("com", "code-app", "CodeApp")
            .ok_or_else(|| anyhow::anyhow!("Could not determine config directory"))?;

        let data_dir = proj_dirs.data_dir().to_path_buf();
        fs::create_dir_all(&data_dir)?;

        let sessions_file = data_dir.join("sessions.msgpack");

        Ok(Self {
            data_dir,
            sessions_file,
        })
    }

    pub fn save_sessions(&self, sessions: &[Session]) -> Result<()> {
        let file = File::create(&self.sessions_file)?;
        let mut writer = BufWriter::new(file);
        write(&mut writer, sessions)?;
        Ok(())
    }

    pub fn load_sessions(&self) -> Result<Vec<Session>> {
        if !self.sessions_file.exists() {
            return Ok(Vec::new());
        }

        let file = File::open(&self.sessions_file)?;
        let reader = BufReader::new(file);
        let sessions = from_read(reader)?;
        Ok(sessions)
    }

    pub fn save_json<T: Serialize>(&self, filename: &str, data: &T) -> Result<()> {
        let file = File::create(self.data_dir.join(filename))?;
        let mut writer = BufWriter::new(file);
        serde_json::to_writer_pretty(&mut writer, data)?;
        Ok(())
    }

    pub fn load_json<T: DeserializeOwned>(&self, filename: &str) -> Result<Option<T>> {
        let path = self.data_dir.join(filename);
        if !path.exists() {
            return Ok(None);
        }

        let file = File::open(path)?;
        let reader = BufReader::new(file);
        let data = serde_json::from_reader(reader)?;
        Ok(Some(data))
    }

    pub fn get_data_dir(&self) -> &PathBuf {
        &self.data_dir
    }
}

// change 004 - Storage layer using msgpack for sessions, JSON for config