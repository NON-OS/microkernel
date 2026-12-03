// NONOS Operating System
// Copyright (C) 2026 NONOS Contributors
//
// This program is free software: you can redistribute it and/or modify
// it under the terms of the GNU Affero General Public License as published by
// the Free Software Foundation, either version 3 of the License, or
// (at your option) any later version.
//
// This program is distributed in the hope that it will be useful,
// but WITHOUT ANY WARRANTY; without even the implied warranty of
// MERCHANTABILITY or FITNESS FOR A PARTICULAR PURPOSE. See the
// GNU Affero General Public License for more details.
//
// You should have received a copy of the GNU Affero General Public License
// along with this program. If not, see <https://www.gnu.org/licenses/>.

extern crate alloc;

use super::account::UserAccount;
use super::session::UserSession;
use super::types::{PrivilegeLevel, SessionState, GID_USERS, UID_DEFAULT, UID_ROOT};
use crate::time::current_ticks;
use alloc::{collections::BTreeMap, string::String};
use core::sync::atomic::{AtomicU32, AtomicU64, Ordering};
use spin::RwLock;

pub struct SessionManager {
    users: RwLock<BTreeMap<u32, UserAccount>>,
    username_map: RwLock<BTreeMap<String, u32>>,
    sessions: RwLock<BTreeMap<u64, UserSession>>,
    next_session_id: AtomicU64,
    next_uid: AtomicU32,
    current_session: AtomicU64,
}

impl SessionManager {
    pub const fn new() -> Self {
        Self {
            users: RwLock::new(BTreeMap::new()),
            username_map: RwLock::new(BTreeMap::new()),
            sessions: RwLock::new(BTreeMap::new()),
            next_session_id: AtomicU64::new(1),
            next_uid: AtomicU32::new(UID_DEFAULT),
            current_session: AtomicU64::new(0),
        }
    }

    /// Starts with no accounts: every account is made with its own password
    /// through `create_user`, so none exists without a credential.
    pub fn init(&self) -> Result<(), &'static str> {
        Ok(())
    }

    fn add_user_internal(&self, user: UserAccount) {
        let uid = user.uid;
        let username = user.username.clone();
        self.users.write().insert(uid, user);
        self.username_map.write().insert(username, uid);
    }

    pub fn create_user(
        &self,
        username: &str,
        password: &str,
        privilege: PrivilegeLevel,
    ) -> Result<u32, &'static str> {
        if self.username_map.read().contains_key(username) {
            return Err("Username already exists");
        }

        let uid = self.next_uid.fetch_add(1, Ordering::SeqCst);
        let mut user = UserAccount::new(uid, GID_USERS, username, password)?;
        user.privilege = privilege;
        self.add_user_internal(user);
        Ok(uid)
    }

    pub fn get_user(&self, uid: u32) -> Option<UserAccount> {
        self.users.read().get(&uid).cloned()
    }

    pub fn get_user_by_name(&self, username: &str) -> Option<UserAccount> {
        let uid = *self.username_map.read().get(username)?;
        self.get_user(uid)
    }

    pub fn login(&self, username: &str, password: &str) -> Result<u64, &'static str> {
        let uid = *self.username_map.read().get(username).ok_or("User not found")?;

        let mut users = self.users.write();
        let user = users.get_mut(&uid).ok_or("User not found")?;

        if user.failed_attempts >= 5 {
            return Err("Account locked due to too many failed attempts");
        }

        if !user.verify_password(password) {
            user.failed_attempts += 1;
            return Err("Invalid password");
        }

        // The session first: a login refused for want of a token changes
        // nothing on the account.
        let session_id = self.next_session_id.fetch_add(1, Ordering::SeqCst);
        let session = UserSession::new(session_id, user)?;
        user.failed_attempts = 0;
        user.last_login = current_ticks();

        self.sessions.write().insert(session_id, session);
        self.current_session.store(session_id, Ordering::SeqCst);

        Ok(session_id)
    }

    pub fn logout(&self, session_id: u64) -> Result<(), &'static str> {
        let mut sessions = self.sessions.write();
        let session = sessions.get_mut(&session_id).ok_or("Session not found")?;
        session.state = SessionState::Terminated;

        if self.current_session.load(Ordering::SeqCst) == session_id {
            self.current_session.store(0, Ordering::SeqCst);
        }

        sessions.remove(&session_id);
        Ok(())
    }

    pub fn get_session(&self, session_id: u64) -> Option<UserSession> {
        self.sessions.read().get(&session_id).cloned()
    }

    pub fn current(&self) -> Option<UserSession> {
        let session_id = self.current_session.load(Ordering::SeqCst);
        if session_id == 0 {
            None
        } else {
            self.get_session(session_id)
        }
    }

    pub fn set_current(&self, session_id: u64) {
        self.current_session.store(session_id, Ordering::SeqCst);
    }

    pub fn set_env(&self, session_id: u64, key: &str, value: &str) -> Result<(), &'static str> {
        self.sessions.write().get_mut(&session_id).ok_or("Session not found")?.set_env(key, value);
        Ok(())
    }

    pub fn chdir(&self, session_id: u64, path: &str) -> Result<(), &'static str> {
        self.sessions.write().get_mut(&session_id).ok_or("Session not found")?.chdir(path)
    }

    pub fn getcwd(&self, session_id: u64) -> Result<String, &'static str> {
        Ok(self.sessions.read().get(&session_id).ok_or("Session not found")?.cwd.clone())
    }

    pub fn elevate(&self, session_id: u64, root_password: &str) -> Result<(), &'static str> {
        let root = self.get_user(UID_ROOT).ok_or("Root user not found")?;
        if !root.verify_password(root_password) {
            return Err("Invalid root password");
        }

        self.sessions.write().get_mut(&session_id).ok_or("Session not found")?.elevated = true;

        Ok(())
    }

    pub fn user_count(&self) -> usize {
        self.users.read().len()
    }

    pub fn session_count(&self) -> usize {
        self.sessions.read().len()
    }
}
