use std::{fmt, fs, io::Write, path::PathBuf, sync::Arc};

use serde::{Deserialize, Serialize};

use crate::settings::AppSettings;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CredentialError {
    Unavailable,
}

pub(crate) trait CredentialStore: Send + Sync {
    fn get(&self, reference: &str) -> Result<Option<String>, CredentialError>;
    fn put(&self, reference: &str, secret: &str) -> Result<(), CredentialError>;
    fn delete(&self, reference: &str) -> Result<(), CredentialError>;
}

struct SystemCredentials;

#[cfg(all(not(test), any(target_os = "macos", target_os = "windows")))]
impl CredentialStore for SystemCredentials {
    fn get(&self, reference: &str) -> Result<Option<String>, CredentialError> {
        let entry =
            keyring::Entry::new("bill-ocr", reference).map_err(|_| CredentialError::Unavailable)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(CredentialError::Unavailable),
        }
    }

    fn put(&self, reference: &str, secret: &str) -> Result<(), CredentialError> {
        keyring::Entry::new("bill-ocr", reference)
            .and_then(|entry| entry.set_password(secret))
            .map_err(|_| CredentialError::Unavailable)
    }

    fn delete(&self, reference: &str) -> Result<(), CredentialError> {
        match keyring::Entry::new("bill-ocr", reference).and_then(|entry| entry.delete_credential())
        {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(CredentialError::Unavailable),
        }
    }
}

#[cfg(any(test, not(any(target_os = "macos", target_os = "windows"))))]
impl CredentialStore for SystemCredentials {
    fn get(&self, _: &str) -> Result<Option<String>, CredentialError> {
        Err(CredentialError::Unavailable)
    }
    fn put(&self, _: &str, _: &str) -> Result<(), CredentialError> {
        Err(CredentialError::Unavailable)
    }
    fn delete(&self, _: &str) -> Result<(), CredentialError> {
        Err(CredentialError::Unavailable)
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CredentialStatus {
    Missing,
    Configured,
    Unavailable,
}

impl CredentialStatus {
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Missing => "Chưa có API key",
            Self::Configured => "API key đã được cấu hình",
            Self::Unavailable => "Không thể truy cập kho credential của hệ điều hành",
        }
    }
}

#[derive(Clone, Default)]
pub(crate) struct SecretReplacement(String);

impl SecretReplacement {
    pub(crate) fn new(secret: &str) -> Self {
        Self(secret.to_owned())
    }
    pub(crate) fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

impl fmt::Debug for SecretReplacement {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretReplacement([REDACTED])")
    }
}

#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    version: u32,
    settings: AppSettings,
    credential_ref: Option<String>,
}

#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyPreferences {
    version: u32,
    settings: ocr::OcrSettings,
    credential_ref: Option<String>,
}

#[derive(Debug)]
pub(crate) struct LoadedSettings {
    settings: AppSettings,
    #[cfg(test)]
    credential_ref: Option<String>,
    credential_status: CredentialStatus,
    needs_migration: bool,
}

impl LoadedSettings {
    pub(crate) fn settings(&self) -> &AppSettings {
        &self.settings
    }
    #[cfg(test)]
    pub(crate) fn credential_ref(&self) -> Option<&str> {
        self.credential_ref.as_deref()
    }
    pub(crate) fn credential_status(&self) -> CredentialStatus {
        self.credential_status
    }
    pub(crate) fn needs_migration(&self) -> bool {
        self.needs_migration
    }
}

#[derive(Debug)]
pub(crate) struct SaveReport {
    cleanup_warning: Option<&'static str>,
    replaced_key: bool,
}

impl SaveReport {
    pub(crate) fn cleanup_warning(&self) -> Option<&'static str> {
        self.cleanup_warning
    }
    pub(crate) fn replaced_key(&self) -> bool {
        self.replaced_key
    }
}

pub(crate) struct SettingsStore {
    directory: PathBuf,
    credentials: Arc<dyn CredentialStore>,
    #[cfg(test)]
    _test_directory: Option<tempfile::TempDir>,
    #[cfg(test)]
    fail_commit: std::sync::atomic::AtomicBool,
    #[cfg(test)]
    commit_gate: std::sync::Mutex<Option<Arc<CommitGateState>>>,
}

impl SettingsStore {
    pub(crate) fn new(directory: PathBuf, credentials: Arc<dyn CredentialStore>) -> Self {
        Self {
            directory,
            credentials,
            #[cfg(test)]
            _test_directory: None,
            #[cfg(test)]
            fail_commit: std::sync::atomic::AtomicBool::new(false),
            #[cfg(test)]
            commit_gate: std::sync::Mutex::new(None),
        }
    }

    #[cfg(not(test))]
    pub(crate) fn system() -> Result<Self, &'static str> {
        let dirs = directories::ProjectDirs::from("", "", "bill-ocr")
            .ok_or("Không tìm thấy thư mục cấu hình")?;
        Ok(Self::new(
            dirs.config_dir().to_path_buf(),
            Arc::new(SystemCredentials),
        ))
    }

    #[cfg(test)]
    pub(crate) fn system() -> Result<Self, &'static str> {
        // Old UI tests must never read personal preferences or the native vault.
        let directory = tempfile::tempdir().map_err(|_| "Không thể tạo thư mục test")?;
        let mut store = Self::new(directory.path().to_path_buf(), Arc::new(SystemCredentials));
        store._test_directory = Some(directory);
        Ok(store)
    }

    // Reading preferences never reads the vault. Save may retain an inaccessible key.
    fn read_preferences(&self) -> Result<(Preferences, bool), &'static str> {
        match fs::read(self.directory.join("settings.json")) {
            Ok(bytes) => {
                let preferences: Preferences = serde_json::from_slice(&bytes).map_err(
                    |_| "Cấu hình ứng dụng không hợp lệ hoặc phiên bản chưa được hỗ trợ",
                )?;
                if preferences.version != 1 {
                    return Err("Phiên bản cấu hình ứng dụng chưa được hỗ trợ");
                }
                return Ok((preferences, false));
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return Err("Không thể đọc cấu hình ứng dụng"),
        }
        match fs::read(self.directory.join("ocr.json")) {
            Ok(bytes) => {
                let legacy: LegacyPreferences =
                    serde_json::from_slice(&bytes).map_err(|_| "Cấu hình OCR cũ không hợp lệ")?;
                if legacy.version != 1 {
                    return Err("Phiên bản cấu hình OCR cũ chưa được hỗ trợ");
                }
                Ok((
                    Preferences {
                        version: 1,
                        settings: AppSettings::new(
                            Default::default(),
                            Default::default(),
                            legacy.settings,
                        ),
                        credential_ref: legacy.credential_ref,
                    },
                    true,
                ))
            }
            Err(error) if error.kind() == std::io::ErrorKind::NotFound => Ok((
                Preferences {
                    version: 1,
                    settings: AppSettings::default(),
                    credential_ref: None,
                },
                false,
            )),
            Err(_) => Err("Không thể đọc cấu hình OCR cũ"),
        }
    }

    pub(crate) fn load(&self) -> Result<LoadedSettings, &'static str> {
        let (preferences, needs_migration) = self.read_preferences()?;
        let credential_status = match preferences.credential_ref.as_deref() {
            None => CredentialStatus::Missing,
            Some(reference) => match self.credentials.get(reference) {
                Ok(Some(secret)) if !secret.is_empty() => CredentialStatus::Configured,
                Ok(_) => CredentialStatus::Missing,
                Err(_) => CredentialStatus::Unavailable,
            },
        };
        Ok(LoadedSettings {
            settings: preferences.settings,
            #[cfg(test)]
            credential_ref: preferences.credential_ref,
            credential_status,
            needs_migration,
        })
    }

    pub(crate) fn save(
        &self,
        settings: &AppSettings,
        replacement: &SecretReplacement,
    ) -> Result<SaveReport, &'static str> {
        let (old, _) = self.read_preferences()?;
        let new_ref = if replacement.is_empty() {
            None
        } else {
            let reference = format!("deepinfra-{}", uuid::Uuid::new_v4());
            self.credentials
                .put(&reference, &replacement.0)
                .map_err(|_| "Không thể lưu API key vào kho credential của hệ điều hành")?;
            Some(reference)
        };
        let preferences = Preferences {
            version: 1,
            settings: settings.clone(),
            credential_ref: new_ref.clone().or_else(|| old.credential_ref.clone()),
        };
        if let Err(error) = self.commit(&preferences) {
            if let Some(reference) = &new_ref
                && self.credentials.delete(reference).is_err()
            {
                // A failed rollback may leave an unreferenced secret, never a plaintext copy.
                tracing::warn!("Không thể dọn credential mới sau khi lưu cấu hình thất bại");
            }
            return Err(error);
        }
        let cleanup_warning = if new_ref.is_some()
            && let Some(reference) = &old.credential_ref
            && self.credentials.delete(reference).is_err()
        {
            Some("Đã lưu cấu hình, nhưng chưa dọn được credential cũ")
        } else {
            None
        };
        Ok(SaveReport {
            cleanup_warning,
            replaced_key: new_ref.is_some(),
        })
    }

    fn commit(&self, preferences: &Preferences) -> Result<(), &'static str> {
        fs::create_dir_all(&self.directory).map_err(|_| "Không thể tạo thư mục cấu hình")?;
        let mut temp = tempfile::NamedTempFile::new_in(&self.directory)
            .map_err(|_| "Không thể tạo file cấu hình tạm")?;
        serde_json::to_writer(&mut temp, preferences).map_err(|_| "Không thể mã hóa cấu hình")?;
        temp.flush().map_err(|_| "Không thể ghi cấu hình")?;
        temp.as_file()
            .sync_all()
            .map_err(|_| "Không thể đồng bộ file cấu hình")?;
        #[cfg(test)]
        {
            if self
                .fail_commit
                .swap(false, std::sync::atomic::Ordering::SeqCst)
            {
                return Err("Không thể thay file cấu hình");
            }
        }
        // tempfile uses rename on Unix, MoveFileExW(REPLACE_EXISTING) on Windows.
        // Never delete the destination before replacing it.
        temp.persist(self.directory.join("settings.json"))
            .map_err(|_| "Không thể thay file cấu hình")?;
        Ok(())
    }

    #[cfg(test)]
    pub(crate) fn fail_next_commit_for_test(&self) {
        self.fail_commit
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    #[cfg(test)]
    pub(crate) async fn wait_for_commit_for_test(&self) {
        let gate = self.commit_gate.lock().unwrap().take();
        if let Some(gate) = gate {
            std::future::poll_fn(|cx| {
                let mut state = gate.state.lock().unwrap();
                state.0 = true;
                if state.1 {
                    std::task::Poll::Ready(())
                } else {
                    state.2 = Some(cx.waker().clone());
                    std::task::Poll::Pending
                }
            })
            .await;
        }
    }

    #[cfg(test)]
    pub(crate) fn pause_next_commit_for_test(&self) -> CommitGate {
        let state = Arc::new(CommitGateState::default());
        *self.commit_gate.lock().unwrap() = Some(state.clone());
        CommitGate(state)
    }
}

#[cfg(test)]
#[derive(Default)]
struct CommitGateState {
    // (worker is waiting, caller released the gate)
    state: std::sync::Mutex<(bool, bool, Option<std::task::Waker>)>,
}

#[cfg(test)]
pub(crate) struct CommitGate(Arc<CommitGateState>);

#[cfg(test)]
impl CommitGate {
    pub(crate) fn is_waiting(&self) -> bool {
        self.0.state.lock().unwrap().0
    }
    pub(crate) fn release(&self) {
        let waker = {
            let mut state = self.0.state.lock().unwrap();
            state.1 = true;
            state.2.take()
        };
        if let Some(waker) = waker {
            waker.wake();
        }
    }
}

#[cfg(test)]
impl Drop for CommitGate {
    fn drop(&mut self) {
        self.release();
    }
}
