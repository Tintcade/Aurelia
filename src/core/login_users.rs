//! Accounts Steam remembers, from `config/loginusers.vdf`.
//!
//! The file names accounts only. It holds no password or token.

use std::path::Path;

use crate::core::vdf_text::{Tok, vdf_tokens};

/// One account known to Steam.
#[derive(Debug, Clone, Default, PartialEq, Eq, serde::Serialize)]
pub struct LoginUser {
    /// SteamID64.
    pub steam_id: u64,
    /// Login name.
    pub account_name: String,
    /// Display name.
    pub persona_name: String,
    /// Steam used this account last.
    pub most_recent: bool,
    /// Steam keeps the login.
    pub remember_password: bool,
    /// Steam signs in without asking.
    pub auto_login: bool,
    /// Last login, Unix seconds.
    pub last_login: Option<u64>,
}

/// Parse `loginusers.vdf`, in file order.
pub fn parse(text: &str) -> Vec<LoginUser> {
    let mut users: Vec<LoginUser> = Vec::new();
    let mut depth = 0usize;
    let mut key: Option<&str> = None;
    // Whether the open block is an account.
    let mut in_user = false;
    for token in vdf_tokens(text) {
        match token {
            Tok::Open(_) => {
                depth += 1;
                if depth == 2 {
                    let id = key.and_then(|k| k.parse::<u64>().ok());
                    in_user = id.is_some();
                    if let Some(steam_id) = id {
                        users.push(LoginUser {
                            steam_id,
                            ..LoginUser::default()
                        });
                    }
                }
                key = None;
            }
            Tok::Close(_) => {
                depth = depth.saturating_sub(1);
                key = None;
            }
            Tok::Str(_, value) => match key.take() {
                None => key = Some(value),
                Some(name) if depth == 2 && in_user => {
                    if let Some(user) = users.last_mut() {
                        set_field(user, name, value);
                    }
                }
                Some(_) => {}
            },
        }
    }
    users
}

fn set_field(user: &mut LoginUser, key: &str, value: &str) {
    let on = value == "1";
    match key.to_ascii_lowercase().as_str() {
        "accountname" => user.account_name = unescape(value),
        "personaname" => user.persona_name = unescape(value),
        "mostrecent" => user.most_recent = on,
        "rememberpassword" => user.remember_password = on,
        // Either name, depending on the client.
        "autologin" | "allowautologin" => user.auto_login |= on,
        "timestamp" => user.last_login = value.parse().ok().filter(|t| *t > 0),
        _ => {}
    }
}

fn unescape(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut chars = value.chars();
    while let Some(c) = chars.next() {
        match c {
            '\\' => out.extend(chars.next()),
            c => out.push(c),
        }
    }
    out
}

/// The account Steam used last, else the first.
pub fn active(users: &[LoginUser]) -> Option<&LoginUser> {
    users.iter().find(|u| u.most_recent).or(users.first())
}

/// Accounts under a Steam root; empty without the file.
pub async fn read(steam_root: &Path) -> std::io::Result<Vec<LoginUser>> {
    match tokio::fs::read(steam_root.join("config/loginusers.vdf")).await {
        Ok(raw) => Ok(parse(&String::from_utf8_lossy(&raw))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Vec::new()),
        Err(e) => Err(e),
    }
}

#[cfg(test)]
mod tests;
