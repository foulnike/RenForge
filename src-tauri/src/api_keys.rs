use reqwest::Url;

const STORAGE_ERROR: &str = "ai_key_storage_error";

fn origin(base_url: &str) -> Result<String, String> {
    let url = Url::parse(base_url.trim()).map_err(|_| STORAGE_ERROR)?;
    if !matches!(url.scheme(), "http" | "https")
        || !url.username().is_empty()
        || url.password().is_some()
        || url.host_str().is_none()
    {
        return Err(STORAGE_ERROR.into());
    }
    Ok(url.origin().ascii_serialization())
}

#[cfg(windows)]
mod store {
    use super::STORAGE_ERROR;
    use keyring::{Entry, Error};

    fn entry(origin: &str) -> Result<Entry, String> {
        Entry::new("com.foulnike.renforge.api", origin).map_err(|_| STORAGE_ERROR.into())
    }

    pub(super) fn read(origin: &str) -> Result<Option<String>, String> {
        match entry(origin)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(Error::NoEntry) => Ok(None),
            Err(_) => Err(STORAGE_ERROR.into()),
        }
    }

    pub(super) fn write(origin: &str, value: &str) -> Result<(), String> {
        let entry = entry(origin)?;
        if value.is_empty() {
            match entry.delete_credential() {
                Ok(()) | Err(Error::NoEntry) => Ok(()),
                Err(_) => Err(STORAGE_ERROR.into()),
            }
        } else {
            entry.set_password(value).map_err(|_| STORAGE_ERROR.into())
        }
    }
}

// Unsupported desktop platforms keep credentials in memory for this session only.
#[cfg(not(windows))]
mod store {
    use std::{
        collections::HashMap,
        sync::{LazyLock, Mutex},
    };
    static SESSION: LazyLock<Mutex<HashMap<String, String>>> = LazyLock::new(Default::default);
    pub(super) fn read(origin: &str) -> Result<Option<String>, String> {
        Ok(SESSION
            .lock()
            .map_err(|_| super::STORAGE_ERROR)?
            .get(origin)
            .cloned())
    }
    pub(super) fn write(origin: &str, value: &str) -> Result<(), String> {
        let mut keys = SESSION.lock().map_err(|_| super::STORAGE_ERROR)?;
        if value.is_empty() {
            keys.remove(origin);
        } else {
            keys.insert(origin.into(), value.into());
        }
        Ok(())
    }
}

pub(crate) fn for_request(url: &Url) -> Result<Option<String>, String> {
    store::read(&origin(url.as_str())?)
}

#[tauri::command]
pub(crate) fn has_api_key(base_url: String) -> Result<bool, String> {
    Ok(store::read(&origin(&base_url)?)?.is_some())
}

#[tauri::command]
pub(crate) fn set_api_key(base_url: String, key: String) -> Result<(), String> {
    store::write(&origin(&base_url)?, key.trim())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn credentials_are_scoped_by_scheme_host_and_port() {
        let a = origin("https://API.example.org:443/v1").unwrap();
        assert_eq!(
            a,
            origin("https://api.example.org/v1/chat/completions").unwrap()
        );
        for other in [
            "http://api.example.org",
            "https://api.example.org:8443",
            "https://other.example.org",
        ] {
            assert_ne!(a, origin(other).unwrap());
        }
        assert!(origin("https://user:pass@api.example.org").is_err());
    }

    #[test]
    #[ignore = "requires an unlocked user credential store"]
    fn test_credential_roundtrip() {
        let host = format!(
            "https://test-{}-{}.invalid",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        );
        assert!(!has_api_key(host.clone()).unwrap());
        set_api_key(host.clone(), "rf-test-only".into()).unwrap();
        let result = for_request(&Url::parse(&format!("{host}/v1/models")).unwrap());
        set_api_key(host.clone(), String::new()).unwrap();
        assert_eq!(result.unwrap().as_deref(), Some("rf-test-only"));
        assert!(!has_api_key(host).unwrap());
    }
}
