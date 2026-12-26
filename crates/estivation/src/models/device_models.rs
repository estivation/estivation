use uuid::Uuid;

pub enum SecureStorageLocation {
    Keychain { identifier: String },
    EnvVar { env_var_name: String },
    TextFile { file_path: String }, // Insecure, only use as fallback and for testing
}

#[derive(Clone)]
pub struct Device {
    pub id: Uuid,
    pub name: Option<String>,
    pub model: Option<String>,
    pub os: Option<String>,
}

impl Device {
    pub fn new(name: Option<String>) -> Self {
        // TODO: update name, model and os
        Self {
            id: Uuid::new_v4(),
            name: name,
            model: None,
            os: None,
        }
    }
}
