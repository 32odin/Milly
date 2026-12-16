use std::collections::HashMap;
use std::io;

use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use base64::Engine;
use sha2::{Digest, Sha256};

use crate::RemoteError;

pub fn random() -> io::Result<String> {
    let mut bytes = [0u8; 32];
    getrandom::fill(&mut bytes)?;
    Ok(URL_SAFE_NO_PAD.encode(bytes))
}

pub fn challenge(verifier: &str) -> String {
    URL_SAFE_NO_PAD.encode(Sha256::digest(verifier))
}

pub fn reply(query: &HashMap<String, String>, state: &str) -> Result<Option<String>, RemoteError> {
    match (query.get("code"), query.get("error")) {
        (Some(code), _) if query.get("state").map(String::as_str) == Some(state) => Ok(Some(code.clone())),
        (Some(_), _) => Err(RemoteError::Failed("ответ входа не совпал с запросом".into())),
        (None, Some(error)) => Err(RemoteError::Failed(format!("облако отказало во входе: {error}"))),
        (None, None) => Ok(None),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn pkce_challenge_and_reply_validation() {
        assert_eq!(challenge("dBjftJeZ4CVP-mB92K27uhbUJU1p1r_wW1gFWFOEjXk"), "E9Melhoa2OwvFrEMTJguCHaoeK1t8URWbuGJSstw-cM");
        let mut query = HashMap::from([("code".to_owned(), "abc".to_owned()), ("state".to_owned(), "s".to_owned())]);
        assert_eq!(reply(&query, "s").unwrap().as_deref(), Some("abc"));
        assert!(reply(&query, "other").is_err());
        query.remove("code");
        query.insert("error".into(), "denied".into());
        assert!(matches!(reply(&query, "s"), Err(RemoteError::Failed(_))));
        assert_eq!(reply(&HashMap::new(), "s").unwrap(), None);
        assert_eq!(random().unwrap().len(), 43);
    }
}
