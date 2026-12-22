//! What the sync needs from the online database: run a list of statements in one transaction.
//! [`super::http`] talks to Turso; the tests use a database in memory.

use rusqlite::types::{ToSql, ToSqlOutput, Value, ValueRef};
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

/// A SQL value, serialized the way Turso's HTTP API expects it (integers as text, blobs as base64).
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
pub enum Val {
    Null,
    Integer {
        #[serde(with = "int_text")]
        value: i64,
    },
    Float {
        value: f64,
    },
    Text {
        value: String,
    },
    Blob {
        #[serde(rename = "base64", with = "blob_text")]
        value: Vec<u8>,
    },
}

/// A row by column name.
pub type Row = BTreeMap<String, Val>;

mod int_text {
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    pub fn serialize<S: Serializer>(v: &i64, s: S) -> Result<S::Ok, S::Error> {
        s.collect_str(v)
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<i64, D::Error> {
        String::deserialize(d)?.parse().map_err(D::Error::custom)
    }
}

mod blob_text {
    use base64::Engine;
    use base64::engine::{DecodePaddingMode, GeneralPurpose, GeneralPurposeConfig};
    use serde::{Deserialize, Deserializer, Serializer, de::Error};
    /// The server may leave out the `=` padding.
    const B64: GeneralPurpose = GeneralPurpose::new(
        &base64::alphabet::STANDARD,
        GeneralPurposeConfig::new().with_decode_padding_mode(DecodePaddingMode::Indifferent),
    );
    pub fn serialize<S: Serializer>(v: &[u8], s: S) -> Result<S::Ok, S::Error> {
        s.serialize_str(&B64.encode(v))
    }
    pub fn deserialize<'de, D: Deserializer<'de>>(d: D) -> Result<Vec<u8>, D::Error> {
        B64.decode(String::deserialize(d)?)
            .map_err(D::Error::custom)
    }
}

impl Val {
    pub fn int(&self) -> i64 {
        match self {
            Val::Integer { value } => *value,
            _ => 0,
        }
    }
    pub fn text(&self) -> &str {
        match self {
            Val::Text { value } => value,
            _ => "",
        }
    }
}

impl From<i64> for Val {
    fn from(value: i64) -> Self {
        Val::Integer { value }
    }
}

impl From<&str> for Val {
    fn from(value: &str) -> Self {
        Val::Text {
            value: value.into(),
        }
    }
}

impl From<ValueRef<'_>> for Val {
    fn from(v: ValueRef<'_>) -> Self {
        match v {
            ValueRef::Null => Val::Null,
            ValueRef::Integer(value) => Val::Integer { value },
            ValueRef::Real(value) => Val::Float { value },
            ValueRef::Text(t) => Val::Text {
                value: String::from_utf8_lossy(t).into_owned(),
            },
            ValueRef::Blob(b) => Val::Blob { value: b.to_vec() },
        }
    }
}

impl ToSql for Val {
    fn to_sql(&self) -> rusqlite::Result<ToSqlOutput<'_>> {
        Ok(ToSqlOutput::Owned(match self {
            Val::Null => Value::Null,
            Val::Integer { value } => Value::Integer(*value),
            Val::Float { value } => Value::Real(*value),
            Val::Text { value } => Value::Text(value.clone()),
            Val::Blob { value } => Value::Blob(value.clone()),
        }))
    }
}

#[derive(Debug, Clone)]
pub struct Stmt {
    pub sql: String,
    pub args: Vec<Val>,
}

impl Stmt {
    pub fn new(sql: impl Into<String>, args: Vec<Val>) -> Self {
        Self {
            sql: sql.into(),
            args,
        }
    }
}

#[derive(Debug, Default)]
pub struct Rows {
    pub cols: Vec<String>,
    pub rows: Vec<Vec<Val>>,
}

#[derive(Debug)]
pub enum RemoteError {
    /// The server could not be reached; nothing was sent.
    Offline,
    /// The connection was lost after sending: the statements may or may not have been applied.
    Interrupted,
    /// The key was refused (wrong, revoked or read-only).
    Refused,
    /// No database at this address (deleted, or a typo).
    Unknown,
    /// The transaction was rolled back because statement `index` failed (`None`: it never began).
    Failed {
        index: Option<usize>,
        message: String,
    },
}

pub trait Remote: Send + Sync {
    /// Runs every statement in one transaction, all or nothing. Returns one result per statement.
    fn batch(&self, write: bool, stmts: &[Stmt]) -> Result<Vec<Rows>, RemoteError>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn values_use_the_wire_format() {
        let json = |v: &Val| serde_json::to_string(v).unwrap();
        assert_eq!(json(&12.into()), r#"{"type":"integer","value":"12"}"#);
        assert_eq!(json(&Val::Null), r#"{"type":"null"}"#);
        let blob = Val::Blob {
            value: vec![1, 2, 255, 4],
        };
        assert_eq!(json(&blob), r#"{"type":"blob","base64":"AQL/BA=="}"#);
        // Padding is optional when reading.
        let read: Val = serde_json::from_str(r#"{"type":"blob","base64":"AQL/BA"}"#).unwrap();
        assert_eq!(read, blob);
        let big: Val =
            serde_json::from_str(r#"{"type":"integer","value":"9007199254740993"}"#).unwrap();
        assert_eq!(big.int(), 9_007_199_254_740_993);
    }
}
