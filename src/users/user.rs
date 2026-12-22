use serde::{Deserialize, Serialize};
use argon2::{Argon2, PasswordHash, PasswordHasher, PasswordVerifier};
use chrono::{DateTime, Utc};
use rand::Rng;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "SCREAMING_SNAKE_CASE")]
pub enum Role {
    Operator,
    Engineer,
    Admin,
}

impl Role {
    pub fn can_read_variables(&self) -> bool {
        true
    }

    pub fn can_write_variables(&self) -> bool {
        matches!(self, Role::Operator | Role::Engineer | Role::Admin)
    }

    pub fn can_configure(&self) -> bool {
        matches!(self, Role::Engineer | Role::Admin)
    }

    pub fn can_manage_users(&self) -> bool {
        matches!(self, Role::Admin)
    }

    pub fn can_administer(&self) -> bool {
        matches!(self, Role::Admin)
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct User {
    pub id: String,
    pub username: String,
    #[serde(skip_serializing)]
    pub password_hash: String,
    pub role: Role,
    pub enabled: bool,
    pub created_at: DateTime<Utc>,
    pub last_login: Option<DateTime<Utc>>,
}

impl User {
    pub fn new(id: String, username: String, password: String, role: Role) -> Self {
        Self {
            id,
            username,
            password_hash: hash_password(&password).unwrap_or_default(),
            role,
            enabled: true,
            created_at: Utc::now(),
            last_login: None,
        }
    }

    pub fn verify_password(&self, password: &str) -> bool {
        verify_password(password, &self.password_hash).unwrap_or(false)
    }

    pub fn update_password(&mut self, new_password: &str) -> bool {
        if let Ok(hash) = hash_password(new_password) {
            self.password_hash = hash;
            true
        } else {
            false
        }
    }
}

pub fn hash_password(password: &str) -> Result<String, argon2::password_hash::Error> {
    let salt: [u8; 16] = rand::thread_rng().gen();
    let salt_b64 = argon2::password_hash::SaltString::encode_b64(&salt)
        .map_err(|_| argon2::password_hash::Error::Encoding)?;

    let argon2 = Argon2::default();
    let hash = argon2.hash_password(password.as_bytes(), &salt_b64)?;

    Ok(hash.to_string())
}

pub fn verify_password(password: &str, hash: &str) -> Result<bool, argon2::password_hash::Error> {
    let parsed_hash = PasswordHash::new(hash)?;
    Ok(Argon2::default().verify_password(password.as_bytes(), &parsed_hash).is_ok())
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AuthToken {
    pub token: String,
    pub user_id: String,
    pub username: String,
    pub role: Role,
    pub expires_at: DateTime<Utc>,
}

impl AuthToken {
    pub fn new(user: &User) -> Self {
        let token = generate_token();
        Self {
            token,
            user_id: user.id.clone(),
            username: user.username.clone(),
            role: user.role,
            expires_at: Utc::now() + chrono::Duration::hours(24),
        }
    }

    pub fn is_expired(&self) -> bool {
        Utc::now() > self.expires_at
    }
}

fn generate_token() -> String {
    let bytes: [u8; 32] = rand::thread_rng().gen();
    hex::encode(bytes)
}

mod hex {
    pub fn encode(bytes: [u8; 32]) -> String {
        bytes.iter().map(|b| format!("{:02x}", b)).collect()
    }
}
