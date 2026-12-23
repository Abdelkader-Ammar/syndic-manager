//! The key of the shared database, kept in Windows Credential Manager: never in the database file,
//! so it is never in a backup either. And the invitation code that carries it to another PC.

use crate::error::{AppError, AppResult};
use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;

const PREFIX: &str = "SYNDIKA-";

#[cfg(windows)]
mod store {
    use super::*;
    fn entry(device: &str) -> AppResult<keyring::Entry> {
        let service = if crate::test_mode() {
            "Syndika test"
        } else {
            "Syndika"
        };
        keyring::Entry::new(service, device).map_err(failed)
    }
    fn failed(e: keyring::Error) -> AppError {
        AppError::validation("sync.key_store", &[("detail", &e.to_string())])
    }
    pub fn save(device: &str, key: &str) -> AppResult<()> {
        entry(device)?.set_password(key).map_err(failed)
    }
    pub fn load(device: &str) -> AppResult<Option<String>> {
        match entry(device)?.get_password() {
            Ok(k) => Ok(Some(k)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(e) => Err(failed(e)),
        }
    }
    pub fn delete(device: &str) -> AppResult<()> {
        match entry(device)?.delete_credential() {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(e) => Err(failed(e)),
        }
    }
}

#[cfg(not(windows))]
mod store {
    use super::*;
    pub fn save(_: &str, _: &str) -> AppResult<()> {
        Err(AppError::validation("sync.key_store", &[("detail", "")]))
    }
    pub fn load(_: &str) -> AppResult<Option<String>> {
        Ok(None)
    }
    pub fn delete(_: &str) -> AppResult<()> {
        Ok(())
    }
}

pub use store::{delete, load, save};

/// Host name of a Turso address (`libsql://…`, `https://…` or the bare host). Only Turso hosts are
/// accepted, so the key is never sent anywhere else.
pub fn parse_host(address: &str) -> AppResult<String> {
    let a = address.trim();
    let host = a.split_once("://").map_or(a, |(_, rest)| rest);
    let host = host.trim_end_matches('/').to_ascii_lowercase();
    let valid = host.ends_with(".turso.io")
        && host
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '.');
    if valid {
        Ok(host)
    } else {
        Err(AppError::validation("sync.bad_address", &[]))
    }
}

/// A key is a signed token: three base64 parts. Spaces and line breaks from a paste are dropped.
pub fn parse_key(key: &str) -> AppResult<String> {
    let key: String = key.split_whitespace().collect();
    let valid = key.split('.').count() == 3
        && key
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '-' | '_' | '.'));
    if valid {
        Ok(key)
    } else {
        Err(AppError::validation("sync.bad_key", &[]))
    }
}

pub fn invite(host: &str, key: &str) -> String {
    format!(
        "{PREFIX}{}",
        URL_SAFE_NO_PAD.encode(format!("{host}\n{key}"))
    )
}

/// Host and key from an invitation code.
pub fn parse_invite(code: &str) -> AppResult<(String, String)> {
    let bad = || AppError::validation("sync.bad_code", &[]);
    let code: String = code.split_whitespace().collect();
    let body = code.strip_prefix(PREFIX).ok_or_else(bad)?;
    let text = URL_SAFE_NO_PAD
        .decode(body)
        .ok()
        .and_then(|b| String::from_utf8(b).ok())
        .ok_or_else(bad)?;
    let (host, key) = text.split_once('\n').ok_or_else(bad)?;
    Ok((
        parse_host(host).map_err(|_| bad())?,
        parse_key(key).map_err(|_| bad())?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn invitation_survives_a_messy_paste() {
        let code = invite("r-x.aws-eu-central-1.turso.io", "aa.bb-_.cc");
        let (a, b) = code.split_at(20);
        let pasted = format!("  {a}\r\n{b} ");
        assert_eq!(
            parse_invite(&pasted).unwrap(),
            ("r-x.aws-eu-central-1.turso.io".into(), "aa.bb-_.cc".into())
        );
        assert!(parse_invite("SYNDIKA-abc").is_err());
        assert!(parse_invite("").is_err());
    }

    #[test]
    fn only_turso_addresses() {
        assert_eq!(
            parse_host(" libsql://a-b.turso.io/ ").unwrap(),
            "a-b.turso.io"
        );
        for bad in [
            "https://evil.example",
            "https://evil.example/.turso.io",
            "https://x@y.turso.io",
            "turso.io",
        ] {
            assert!(parse_host(bad).is_err(), "{bad}");
        }
    }

    /// Writes to the real Windows Credential Manager, under a throwaway name.
    #[cfg(windows)]
    #[test]
    fn key_is_saved_and_deleted() {
        let device = format!("test-{}", std::process::id());
        assert_eq!(load(&device).unwrap(), None);
        save(&device, &"k".repeat(900)).unwrap();
        assert_eq!(load(&device).unwrap().unwrap().len(), 900);
        delete(&device).unwrap();
        delete(&device).unwrap();
        assert_eq!(load(&device).unwrap(), None);
    }
}
