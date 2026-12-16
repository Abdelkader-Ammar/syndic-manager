//! `data:<mime>;base64,<payload>` encoding used to move the logo across IPC.

use base64::{Engine, engine::general_purpose::STANDARD};

pub fn encode(mime: &str, data: &[u8]) -> String {
    format!("data:{mime};base64,{}", STANDARD.encode(data))
}

/// Returns `(mime, bytes)` for a base64 data URL, `None` for anything else.
pub fn decode(url: &str) -> Option<(String, Vec<u8>)> {
    let rest = url.strip_prefix("data:")?;
    let (meta, payload) = rest.split_once(',')?;
    let mime = meta.strip_suffix(";base64")?;
    let bytes = STANDARD.decode(payload.trim()).ok()?;
    Some((mime.to_string(), bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip() {
        let url = encode("image/png", &[0, 1, 2, 250]);
        assert_eq!(url, "data:image/png;base64,AAEC+g==");
        assert_eq!(
            decode(&url),
            Some(("image/png".to_string(), vec![0, 1, 2, 250]))
        );
    }

    #[test]
    fn rejects_non_base64_or_garbage() {
        assert_eq!(decode("data:image/png,abc"), None);
        assert_eq!(decode("hello"), None);
        assert_eq!(decode("data:image/png;base64,***"), None);
    }
}
