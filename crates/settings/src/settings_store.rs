//! Persistence cho settings trên đĩa và credential store của hệ điều hành. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{fmt, fs, io::Write, path::PathBuf, sync::Arc, sync::Mutex};

use serde::{Deserialize, Serialize};

use crate::settings::AppSettings;

/// Enum `CredentialError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `CredentialError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CredentialError {
    Missing,
    Unavailable,
}

/// Trait `CredentialStore` định nghĩa hợp đồng hành vi để các kiểu liên quan có thể được dùng thông qua cùng một interface.
/// Usage: implement `CredentialStore` cho kiểu cần tích hợp, sau đó truyền kiểu đó vào API yêu cầu contract này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub trait CredentialStore: Send + Sync {
    // Hàm `get` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `get` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn get(&self, reference: &str) -> Result<Option<String>, CredentialError>;
    // Hàm `put` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `put` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn put(&self, reference: &str, secret: &str) -> Result<(), CredentialError>;
    // Hàm `delete` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `delete` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn delete(&self, reference: &str) -> Result<(), CredentialError>;
}

// Kiểu `SystemCredentials` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `SystemCredentials` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct SystemCredentials;

// Khối `impl` liên kết hành vi của `SystemCredentials` với các trait hoặc method được khai báo bên trong.
// #[cfg(all(not(test), any(target_os = "macos", target_os = "windows")))]
impl CredentialStore for SystemCredentials {
    // Hàm `get` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `get` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn get(&self, reference: &str) -> Result<Option<String>, CredentialError> {
        let entry =
            keyring::Entry::new("bill-ocr", reference).map_err(|_| CredentialError::Unavailable)?;
        match entry.get_password() {
            Ok(secret) => Ok(Some(secret)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(_) => Err(CredentialError::Unavailable),
        }
    }

    // Hàm `put` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `put` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn put(&self, reference: &str, secret: &str) -> Result<(), CredentialError> {
        keyring::Entry::new("bill-ocr", reference)
            .and_then(|entry| entry.set_password(secret))
            .map_err(|_| CredentialError::Unavailable)
    }

    // Hàm `delete` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `delete` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn delete(&self, reference: &str) -> Result<(), CredentialError> {
        match keyring::Entry::new("bill-ocr", reference).and_then(|entry| entry.delete_credential())
        {
            Ok(()) | Err(keyring::Error::NoEntry) => Ok(()),
            Err(_) => Err(CredentialError::Unavailable),
        }
    }
}

// Khối `impl` liên kết hành vi của `SystemCredentials` với các trait hoặc method được khai báo bên trong.
// #[cfg(any(test, not(any(target_os = "macos", target_os = "windows"))))]
// impl CredentialStore for SystemCredentials {
//     // Hàm `get` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
//     // Usage: gọi `get` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
//     // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
//     fn get(&self, _: &str) -> Result<Option<String>, CredentialError> {
//         Err(CredentialError::Unavailable)
//     }
//     // Hàm `put` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
//     // Usage: gọi `put` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
//     // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
//     fn put(&self, _: &str, _: &str) -> Result<(), CredentialError> {
//         Err(CredentialError::Unavailable)
//     }
//     // Hàm `delete` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
//     // Usage: gọi `delete` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
//     // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
//     fn delete(&self, _: &str) -> Result<(), CredentialError> {
//         Err(CredentialError::Unavailable)
//     }
// }

/// Enum `CredentialStatus` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `CredentialStatus` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum CredentialStatus {
    Missing,
    Configured,
    Unavailable,
}

// Khối `impl` liên kết hành vi của `CredentialStatus` với các trait hoặc method được khai báo bên trong.
impl CredentialStatus {
    /// Hàm `message` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `message` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn message(self) -> &'static str {
        match self {
            Self::Missing => "Chưa có API key",
            Self::Configured => "API key đã được cấu hình",
            Self::Unavailable => "Không thể truy cập kho credential của hệ điều hành",
        }
    }
}

/// Kiểu `SecretReplacement` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `SecretReplacement` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Default)]
pub struct SecretReplacement(String);

// Khối `impl` liên kết hành vi của `SecretReplacement` với các trait hoặc method được khai báo bên trong.
impl SecretReplacement {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(secret: &str) -> Self {
        Self(secret.to_string())
    }
    /// Hàm `is_empty` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_empty` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn is_empty(&self) -> bool {
        self.0.is_empty()
    }
}

// Khối `impl` liên kết hành vi của `fmt` với các trait hoặc method được khai báo bên trong.
impl fmt::Debug for SecretReplacement {
    // Hàm `fmt` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `fmt` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("SecretReplacement([REDACTED])")
    }
}

// Kiểu `Preferences` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Preferences` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
struct Preferences {
    version: u32,
    settings: AppSettings,
    credential_ref: Option<String>,
}

// Kiểu `LegacyPreferences` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `LegacyPreferences` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct LegacyPreferences {
    version: u32,
    settings: ocr::OcrSettings,
    credential_ref: Option<String>,
}

/// Kiểu `LoadedSettings` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `LoadedSettings` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub struct LoadedSettings {
    settings: AppSettings,
    #[cfg(test)]
    credential_ref: Option<String>,
    credential_status: CredentialStatus,
    needs_migration: bool,
}

// Khối `impl` liên kết hành vi của `LoadedSettings` với các trait hoặc method được khai báo bên trong.
impl LoadedSettings {
    /// Hàm `settings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `settings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn settings(&self) -> &AppSettings {
        &self.settings
    }
    /// Hàm `credential_ref` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `credential_ref` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn credential_ref(&self) -> Option<&str> {
        self.credential_ref.as_deref()
    }
    /// Hàm `credential_status` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `credential_status` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn credential_status(&self) -> CredentialStatus {
        self.credential_status
    }
    /// Hàm `needs_migration` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `needs_migration` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn needs_migration(&self) -> bool {
        self.needs_migration
    }
}

/// Kiểu `SaveReport` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `SaveReport` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub struct SaveReport {
    cleanup_warning: Option<&'static str>,
    replaced_key: bool,
}

// Khối `impl` liên kết hành vi của `SaveReport` với các trait hoặc method được khai báo bên trong.
impl SaveReport {
    /// Hàm `cleanup_warning` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `cleanup_warning` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn cleanup_warning(&self) -> Option<&'static str> {
        self.cleanup_warning
    }
    /// Hàm `replaced_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `replaced_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn replaced_key(&self) -> bool {
        self.replaced_key
    }
}

/// Kiểu `SettingsStore` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `SettingsStore` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct SettingsStore {
    directory: PathBuf,
    credentials: Arc<CredentialService>,
    #[cfg(test)]
    _test_directory: Option<tempfile::TempDir>,
    #[cfg(test)]
    fail_commit: std::sync::atomic::AtomicBool,
    #[cfg(test)]
    commit_gate: std::sync::Mutex<Option<Arc<CommitGateState>>>,
}

// Khối `impl` liên kết hành vi của `SettingsStore` với các trait hoặc method được khai báo bên trong.
impl SettingsStore {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(directory: PathBuf, credentials: Arc<CredentialService>) -> Self {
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

    /// Hàm `system` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `system` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(not(test))]
    pub fn system() -> Result<Self, &'static str> {
        let backend: Arc<dyn CredentialStore> = Arc::new(SystemCredentials);
        let credential_service = Arc::new(CredentialService::new(backend));

        let dirs = directories::ProjectDirs::from("", "", "bill-ocr")
            .ok_or("Không tìm thấy thư mục cấu hình")?;
        Ok(Self::new(
            dirs.config_dir().to_path_buf(),
            credential_service
        ))
    }

    /// Hàm `system` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `system` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub fn system() -> Result<Self, &'static str> {
        // Old UI tests must never read personal preferences or the native vault.
        let backend: Arc<dyn CredentialStore> = Arc::new(SystemCredentials);
        let credential_service = Arc::new(CredentialService::new(backend));

        let directory = tempfile::tempdir().map_err(|_| "Không thể tạo thư mục test")?;
        let mut store = Self::new(directory.path().to_path_buf(), credential_service);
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

    /// Hàm `load` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `load` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn load(&self) -> Result<LoadedSettings, &'static str> {
        let (preferences, needs_migration) = self.read_preferences()?;

        self.credentials.set_active_ref(preferences.credential_ref.clone());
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

    /// Hàm `save` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `save` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn save(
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
    
    pub fn credential_service(&self) -> Arc<CredentialService> {
        self.credentials.clone()
    }

    // Hàm `commit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `commit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    /// Hàm `fail_next_commit_for_test` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `fail_next_commit_for_test` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn fail_next_commit_for_test(&self) {
        self.fail_commit
            .store(true, std::sync::atomic::Ordering::SeqCst);
    }

    /// Hàm `wait_for_commit_for_test` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `wait_for_commit_for_test` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

    /// Hàm `pause_next_commit_for_test` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `pause_next_commit_for_test` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn pause_next_commit_for_test(&self) -> CommitGate {
        let state = Arc::new(CommitGateState::default());
        *self.commit_gate.lock().unwrap() = Some(state.clone());
        CommitGate(state)
    }
}

pub struct CredentialService {
    store: Arc<dyn CredentialStore>,
    active_ref: Mutex<Option<String>>,
}
impl CredentialService {
    pub fn new(store: Arc<dyn CredentialStore>) -> Self {
        Self {
            store,
            active_ref: Mutex::new(None),
        }
    }

    pub(crate) fn set_active_ref(&self, reference: Option<String>) {
        *self.active_ref.lock().expect("credential lock poisoned") = reference;
    }

    pub fn resolve_api_key(&self) -> Result<String, CredentialError> {
        let reference = self
            .active_ref
            .lock()
            .expect("credential lock poisoned")
            .clone()
            .ok_or(CredentialError::Missing)?;

        self.store
            .get(&reference)?
            .filter(|secret| !secret.is_empty())
            .ok_or(CredentialError::Missing)
    }


    fn get(&self, reference: &str) -> Result<Option<String>, CredentialError> {
        self.store.get(reference)
    }
    // Hàm `put` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `put` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn put(&self, reference: &str, secret: &str) -> Result<(), CredentialError> {
        self.store.put(reference, secret)
    }
    // Hàm `delete` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `delete` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn delete(&self, reference: &str) -> Result<(), CredentialError> {
        self.store.delete(reference)
    }
}

// Kiểu `CommitGateState` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `CommitGateState` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(test)]
#[derive(Default)]
struct CommitGateState {
    // (worker is waiting, caller released the gate)
    state: std::sync::Mutex<(bool, bool, Option<std::task::Waker>)>,
}

/// Kiểu `CommitGate` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `CommitGate` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(test)]
pub(crate) struct CommitGate(Arc<CommitGateState>);

// Khối `impl` liên kết hành vi của `CommitGate` với các trait hoặc method được khai báo bên trong.
#[cfg(test)]
impl CommitGate {
    /// Hàm `is_waiting` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `is_waiting` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn is_waiting(&self) -> bool {
        self.0.state.lock().unwrap().0
    }
    /// Hàm `release` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `release` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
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

// Khối `impl` liên kết hành vi của `CommitGate` với các trait hoặc method được khai báo bên trong.
#[cfg(test)]
impl Drop for CommitGate {
    // Hàm `drop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `drop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn drop(&mut self) {
        self.release();
    }
}
