use crate::error::{Error, Result};
use crate::users::user::{AuthToken, Role, User};
use parking_lot::RwLock;
use std::collections::HashMap;
use std::sync::Arc;

pub struct AuthService {
    users: Arc<RwLock<HashMap<String, User>>>,
    tokens: Arc<RwLock<HashMap<String, AuthToken>>>,
}

impl Default for AuthService {
    fn default() -> Self {
        Self::new()
    }
}

impl AuthService {
    pub fn new() -> Self {
        Self {
            users: Arc::new(RwLock::new(HashMap::new())),
            tokens: Arc::new(RwLock::new(HashMap::new())),
        }
    }

    pub fn add_user(&self, user: User) {
        self.users.write().insert(user.id.clone(), user);
    }

    pub fn get_user(&self, id: &str) -> Option<User> {
        self.users.read().get(id).cloned()
    }

    pub fn get_user_by_username(&self, username: &str) -> Option<User> {
        self.users
            .read()
            .values()
            .find(|u| u.username == username)
            .cloned()
    }

    pub fn get_all_users(&self) -> Vec<User> {
        self.users.read().values().cloned().collect()
    }

    pub fn login(&self, username: &str, password: &str) -> Result<AuthToken> {
        let users = self.users.read();
        let user = users
            .values()
            .find(|u| u.username == username && u.enabled)
            .ok_or_else(|| Error::Authentication("Invalid username or password".to_string()))?;

        if !user.verify_password(password) {
            return Err(Error::Authentication("Invalid username or password".to_string()));
        }

        drop(users);

        let mut users = self.users.write();
        if let Some(user) = users.get_mut(&user.id) {
            user.last_login = Some(chrono::Utc::now());
        }
        drop(users);

        let token = AuthToken::new(&user);
        self.tokens.write().insert(token.token.clone(), token.clone());

        Ok(token)
    }

    pub fn logout(&self, token: &str) -> Result<()> {
        let mut tokens = self.tokens.write();
        tokens.remove(token);
        Ok(())
    }

    pub fn validate_token(&self, token: &str) -> Result<User> {
        let tokens = self.tokens.read();
        let auth_token = tokens
            .get(token)
            .ok_or_else(|| Error::Authentication("Invalid token".to_string()))?;

        if auth_token.is_expired() {
            drop(tokens);
            let mut tokens = self.tokens.write();
            tokens.remove(token);
            return Err(Error::Authentication("Token expired".to_string()));
        }

        drop(tokens);

        let users = self.users.read();
        users
            .get(&auth_token.user_id)
            .cloned()
            .ok_or_else(|| Error::Authentication("User not found".to_string()))
    }

    pub fn remove_user(&self, id: &str) -> Option<User> {
        self.users.write().remove(id)
    }

    pub fn update_user(&self, user: User) -> Result<()> {
        if self.users.read().contains_key(&user.id) {
            self.users.write().insert(user.id.clone(), user);
            Ok(())
        } else {
            Err(Error::Validation("User not found".to_string()))
        }
    }
}

pub struct PermissionChecker {
    auth_service: Arc<AuthService>,
}

impl PermissionChecker {
    pub fn new(auth_service: Arc<AuthService>) -> Self {
        Self { auth_service }
    }

    pub fn check_permission(&self, token: &str, required_role: Role) -> Result<User> {
        let user = self.auth_service.validate_token(token)?;

        if !user.role.can_administer() && user.role != required_role {
            if required_role == Role::Operator && !user.role.can_read_variables() {
                return Err(Error::Authorization(
                    "Insufficient permissions".to_string(),
                ));
            }
        }

        Ok(user)
    }
}
