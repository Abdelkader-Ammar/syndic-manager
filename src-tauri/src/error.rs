use serde::{Serialize, Serializer};

/// Every error that can cross the IPC boundary. Serialized to the UI as a message key such as
/// `unit.exists|code=V-1`, which the UI translates (see `src/lib/i18n`).
#[derive(Debug, thiserror::Error)]
pub enum AppError {
    #[error("error.db|detail={0}")]
    Db(#[from] rusqlite::Error),
    #[error("error.migration|detail={0}")]
    Migration(#[from] rusqlite_migration::Error),
    #[error("error.io|detail={0}")]
    Io(#[from] std::io::Error),
    #[error("setting.unknown|key={0}")]
    InvalidSetting(String),
    /// A user-facing validation message key, built with [`msg`].
    #[error("{0}")]
    Validation(String),
    #[error("error.startup|detail={0}")]
    Startup(String),
    /// A document (receipt, report) could not be rendered.
    #[error("error.pdf|detail={0}")]
    Pdf(String),
}

/// Builds a message key with parameters: `key|name=value|...`.
/// `|` and `=` inside values are replaced by look-alikes so the format stays parseable.
pub fn msg(key: &str, params: &[(&str, &str)]) -> String {
    let mut out = key.to_string();
    for (k, v) in params {
        out.push('|');
        out.push_str(k);
        out.push('=');
        out.push_str(&v.replace('|', "¦").replace('=', "＝"));
    }
    out
}

impl AppError {
    pub fn validation(key: &str, params: &[(&str, &str)]) -> Self {
        AppError::Validation(msg(key, params))
    }
}

impl Serialize for AppError {
    fn serialize<S: Serializer>(&self, s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&self.to_string())
    }
}

pub type AppResult<T> = Result<T, AppError>;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn message_key_with_params() {
        assert_eq!(
            msg("unit.exists", &[("code", "V-1")]),
            "unit.exists|code=V-1"
        );
        assert_eq!(msg("logo.too_large", &[]), "logo.too_large");
    }

    #[test]
    fn message_params_cannot_break_the_format() {
        assert_eq!(
            msg("category.exists", &[("name", "A|b=c")]),
            "category.exists|name=A¦b＝c"
        );
    }

    #[test]
    fn validation_serializes_as_key() {
        let e = AppError::validation("unit.code_required", &[]);
        assert_eq!(serde_json::to_string(&e).unwrap(), "\"unit.code_required\"");
    }
}
