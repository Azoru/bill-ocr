use thiserror::Error;

const KEYRING_SERVICE: &str = "my-bill-ocr";
const KEYRING_USERNAME_PREFIX: &str = "provider-api-key:";

/// Errors returned by the credential boundary without exposing secret values.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Error)]
pub enum CredentialError {
    /// The credential value was empty.
    #[error("credential cannot be empty")]
    EmptyCredential,
    /// The platform credential backend could not complete the operation.
    #[error("credential backend operation failed")]
    Backend,
}

/// Boundary for provider credentials. Implementations must not log or serialize secrets.
pub trait CredentialStore: Send + Sync {
    /// Stores an API key for a provider.
    fn set_api_key(&self, provider_id: &str, api_key: &str) -> Result<(), CredentialError>;

    /// Reads a provider API key, returning `None` when no credential is stored.
    fn get_api_key(&self, provider_id: &str) -> Result<Option<String>, CredentialError>;

    /// Removes a provider API key.
    fn delete_api_key(&self, provider_id: &str) -> Result<(), CredentialError>;
}

/// OS-backed credential store using the platform keychain.
#[derive(Debug, Clone, Copy, Default)]
pub struct KeyringCredentialStore;

impl KeyringCredentialStore {
    /// Creates a keyring-backed credential store.
    pub const fn new() -> Self {
        Self
    }

    fn entry(provider_id: &str) -> Result<keyring::Entry, CredentialError> {
        let username = format!("{KEYRING_USERNAME_PREFIX}{provider_id}");
        keyring::Entry::new(KEYRING_SERVICE, &username).map_err(|_| CredentialError::Backend)
    }
}

impl CredentialStore for KeyringCredentialStore {
    fn set_api_key(&self, provider_id: &str, api_key: &str) -> Result<(), CredentialError> {
        if api_key.is_empty() {
            return Err(CredentialError::EmptyCredential);
        }
        Self::entry(provider_id)?
            .set_password(api_key)
            .map_err(|_| CredentialError::Backend)
    }

    fn get_api_key(&self, provider_id: &str) -> Result<Option<String>, CredentialError> {
        match Self::entry(provider_id)?.get_password() {
            Ok(value) => Ok(Some(value)),
            Err(_) => Ok(None),
        }
    }

    fn delete_api_key(&self, provider_id: &str) -> Result<(), CredentialError> {
        match Self::entry(provider_id)?.delete_credential() {
            Ok(()) => Ok(()),
            Err(_) => Ok(()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::HashMap;
    use std::sync::Mutex;

    #[derive(Default)]
    struct FakeCredentialStore {
        values: Mutex<HashMap<String, String>>,
    }

    impl CredentialStore for FakeCredentialStore {
        fn set_api_key(&self, provider_id: &str, api_key: &str) -> Result<(), CredentialError> {
            if api_key.is_empty() {
                return Err(CredentialError::EmptyCredential);
            }
            self.values
                .lock()
                .map_err(|_| CredentialError::Backend)?
                .insert(provider_id.to_owned(), api_key.to_owned());
            Ok(())
        }

        fn get_api_key(&self, provider_id: &str) -> Result<Option<String>, CredentialError> {
            Ok(self
                .values
                .lock()
                .map_err(|_| CredentialError::Backend)?
                .get(provider_id)
                .cloned())
        }

        fn delete_api_key(&self, provider_id: &str) -> Result<(), CredentialError> {
            self.values
                .lock()
                .map_err(|_| CredentialError::Backend)?
                .remove(provider_id);
            Ok(())
        }
    }

    #[test]
    fn credential_store_round_trip_is_scoped_by_provider() {
        let store = FakeCredentialStore::default();
        store
            .set_api_key("deepinfra", "secret-value")
            .expect("fixture credential is non-empty");

        assert_eq!(
            store
                .get_api_key("deepinfra")
                .expect("fixture lookup succeeds"),
            Some("secret-value".to_owned())
        );
        assert_eq!(
            store.get_api_key("other").expect("fixture lookup succeeds"),
            None
        );
    }

    #[test]
    fn empty_credential_is_rejected_before_backend_access() {
        let store = FakeCredentialStore::default();

        assert_eq!(
            store.set_api_key("deepinfra", "").unwrap_err(),
            CredentialError::EmptyCredential
        );
    }
}
