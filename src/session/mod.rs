use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};
use uuid::Uuid;
use chrono::{DateTime, Utc};
use anyhow::Result;
use crate::storage::Storage;

pub type SessionId = Uuid;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Session {
    pub id: SessionId,
    pub name: String,
    pub description: String,
    pub working_directory: PathBuf,
    pub created_at: DateTime<Utc>,
    pub updated_at: DateTime<Utc>,
    pub last_active: Option<DateTime<Utc>>,
    pub tags: Vec<String>,
    pub metadata: SessionMetadata,
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct SessionMetadata {
    pub total_commands: u64,
    pub total_tokens: u64,
    pub tools_used: Vec<String>,
    pub git_commits: u32,
    pub files_changed: u32,
    pub duration_seconds: u64,
}

impl Session {
    pub fn new(name: String, working_directory: PathBuf) -> Self {
        let now = Utc::now();
        Self {
            id: Uuid::new_v4(),
            name,
            description: String::new(),
            working_directory,
            created_at: now,
            updated_at: now,
            last_active: None,
            tags: Vec::new(),
            metadata: SessionMetadata::default(),
        }
    }

    pub fn update_activity(&mut self) {
        self.last_active = Some(Utc::now());
        self.updated_at = Utc::now();
    }
}

pub struct SessionManager {
    storage: Arc<Storage>,
    sessions: Arc<Mutex<HashMap<SessionId, Session>>>,
    active_session: Arc<Mutex<Option<SessionId>>>,
}

impl SessionManager {
    pub fn new(storage: Arc<Storage>) -> Self {
        Self {
            storage,
            sessions: Arc::new(Mutex::new(HashMap::new())),
            active_session: Arc::new(Mutex::new(None)),
        }
    }

    pub fn create_session(&self, name: String, working_directory: PathBuf) -> Result<Session> {
        let session = Session::new(name, working_directory);
        let id = session.id;

        {
            let mut sessions = self.sessions.lock().unwrap();
            sessions.insert(id, session.clone());
        }

        self.save_sessions()?;
        Ok(session)
    }

    pub fn get_session(&self, id: SessionId) -> Option<Session> {
        let sessions = self.sessions.lock().unwrap();
        sessions.get(&id).cloned()
    }

    pub fn get_all_sessions(&self) -> Vec<Session> {
        let sessions = self.sessions.lock().unwrap();
        sessions.values().cloned().collect()
    }

    pub fn delete_session(&self, id: SessionId) -> Result<()> {
        {
            let mut sessions = self.sessions.lock().unwrap();
            sessions.remove(&id);
        }
        self.save_sessions()?;
        Ok(())
    }

    pub fn update_session(&self, session: Session) -> Result<()> {
        {
            let mut sessions = self.sessions.lock().unwrap();
            sessions.insert(session.id, session);
        }
        self.save_sessions()?;
        Ok(())
    }

    pub fn set_active_session(&self, id: Option<SessionId>) {
        let mut active = self.active_session.lock().unwrap();
        *active = id;
    }

    pub fn get_active_session(&self) -> Option<SessionId> {
        *self.active_session.lock().unwrap()
    }

    pub fn load_sessions(&self) -> Result<()> {
        let sessions: Vec<Session> = self.storage.load_sessions()?;
        let mut map = self.sessions.lock().unwrap();
        for session in sessions {
            map.insert(session.id, session);
        }
        Ok(())
    }

    pub fn save_sessions(&self) -> Result<()> {
        let sessions = self.sessions.lock().unwrap();
        let vec: Vec<Session> = sessions.values().cloned().collect();
        self.storage.save_sessions(&vec)?;
        Ok(())
    }

    pub fn search_sessions(&self, query: &str) -> Vec<Session> {
        let sessions = self.sessions.lock().unwrap();
        let query_lower = query.to_lowercase();
        sessions
            .values()
            .filter(|s| {
                s.name.to_lowercase().contains(&query_lower)
                    || s.description.to_lowercase().contains(&query_lower)
                    || s.tags.iter().any(|t| t.to_lowercase().contains(&query_lower))
            })
            .cloned()
            .collect()
    }
}

// change 003 - Session management with UUID, metadata, and storage integration