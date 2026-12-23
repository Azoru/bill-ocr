//! Central settings contracts: these call the production store/controller, not a fake service.
//! Only credentials and the final file-commit fault are injected. No personal OS vault is used.

use std::{
    collections::BTreeMap,
    fs,
    sync::{Arc, Mutex},
    time::Duration,
};

use gpui_kit::base::Root;
use gpui_kit::component::{ActiveTheme as _, ThemeMode, WindowExt as _};
use gpui_kit::test::{
    TestAppContextExt as _, TestEventExt as _, TestQueryExt as _, TestWindowExt as _,
};
use gpui_kit::{
    App, AppContext as _, Entity, MouseButton, TestAppContext, Window, init, px, size,
};
use ocr::{DEFAULT_DEEPINFRA_MODEL, OcrProvider, OcrSettings, SUPPORTED_OCR_MODELS};

use crate::appearance::{Density, ThemePreference};
use crate::settings::{
    AppSettings, ApplyState, SettingsDraft, install_settings_store, settings_controller,
};
use crate::settings_store::{
    CredentialError, CredentialStatus, CredentialStore, SecretReplacement, SettingsStore,
};
use crate::shell::{AppScreen, AppShell, open_app_window};

// Hằng `OLD_KEY` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `OLD_KEY` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const OLD_KEY: &str = "fake-key-cũ-ễ-😀";
// Hằng `NEW_KEY` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `NEW_KEY` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const NEW_KEY: &str = "fake-key-mới-ế-😀";

// Hàm `app_settings_global_reads_the_registered_snapshot` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `app_settings_global_reads_the_registered_snapshot` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn app_settings_global_reads_the_registered_snapshot(cx: &mut TestAppContext) {
    cx.update(|cx| {
        cx.set_global(AppSettings::new(
            ThemePreference::Dark,
            Density::Compact,
            OcrSettings::default(),
        ));

        let settings = AppSettings::global(cx);

        assert_eq!(settings.theme(), ThemePreference::Dark);
        assert_eq!(settings.density(), Density::Compact);
    });
}

// Hàm `app_settings_global_mut_updates_the_registered_snapshot` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `app_settings_global_mut_updates_the_registered_snapshot` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
fn app_settings_global_mut_updates_the_registered_snapshot(cx: &mut TestAppContext) {
    cx.update(|cx| {
        cx.set_global(AppSettings::default());

        AppSettings::global_mut(cx).theme = ThemePreference::Dark;
        AppSettings::global_mut(cx).density = Density::Compact;

        assert_eq!(AppSettings::global(cx).theme(), ThemePreference::Dark);
        assert_eq!(AppSettings::global(cx).density(), Density::Compact);
    });
}

// Kiểu `CredentialState` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `CredentialState` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Default)]
struct CredentialState {
    keys: BTreeMap<String, String>,
    calls: Vec<&'static str>,
    fail_read: bool,
    fail_put: bool,
    fail_delete: bool,
}

// Kiểu `FakeCredentials` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `FakeCredentials` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Default)]
struct FakeCredentials(Arc<Mutex<CredentialState>>);

// Khối `impl` liên kết hành vi của `FakeCredentials` với các trait hoặc method được khai báo bên trong.
impl CredentialStore for FakeCredentials {
    // Hàm `get` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `get` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn get(&self, reference: &str) -> Result<Option<String>, CredentialError> {
        let mut state = self.0.lock().unwrap();
        state.calls.push("get");
        if state.fail_read {
            return Err(CredentialError::Unavailable);
        }
        Ok(state.keys.get(reference).cloned())
    }

    // Hàm `put` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `put` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn put(&self, reference: &str, secret: &str) -> Result<(), CredentialError> {
        let mut state = self.0.lock().unwrap();
        state.calls.push("put");
        if state.fail_put {
            return Err(CredentialError::Unavailable);
        }
        state.keys.insert(reference.into(), secret.into());
        Ok(())
    }

    // Hàm `delete` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `delete` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn delete(&self, reference: &str) -> Result<(), CredentialError> {
        let mut state = self.0.lock().unwrap();
        state.calls.push("delete");
        if state.fail_delete {
            return Err(CredentialError::Unavailable);
        }
        state.keys.remove(reference);
        Ok(())
    }
}

// Kiểu `Fixture` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Fixture` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct Fixture {
    dir: tempfile::TempDir,
    credentials: FakeCredentials,
    store: Arc<SettingsStore>,
}

// Khối `impl` liên kết hành vi của `Fixture` với các trait hoặc method được khai báo bên trong.
impl Fixture {
    // Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new() -> Self {
        let dir = tempfile::tempdir().unwrap();
        let credentials = FakeCredentials::default();
        let store = Arc::new(SettingsStore::new(
            dir.path().to_path_buf(),
            Arc::new(credentials.clone()),
        ));
        Self {
            dir,
            credentials,
            store,
        }
    }

    // Hàm `file` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `file` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn file(&self) -> std::path::PathBuf {
        self.dir.path().join("settings.json")
    }

    // Hàm `seed` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `seed` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn seed(&self) {
        self.store
            .save(&AppSettings::default(), &SecretReplacement::new(OLD_KEY))
            .unwrap();
        self.credentials.0.lock().unwrap().calls.clear();
    }

    // Hàm `write_legacy` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `write_legacy` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn write_legacy(&self) {
        self.credentials
            .0
            .lock()
            .unwrap()
            .keys
            .insert("legacy-key".into(), OLD_KEY.into());
        fs::write(
            self.dir.path().join("ocr.json"),
            serde_json::to_vec(&serde_json::json!({
                "version": 1,
                "settings": OcrSettings::new(OcrProvider::DeepInfra, "mô-hình-ễ-😀", 3, 17).unwrap(),
                "credential_ref": "legacy-key",
            })).unwrap(),
        ).unwrap();
    }
}

// Hàm `changed_settings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `changed_settings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn changed_settings() -> AppSettings {
    AppSettings::new(
        ThemePreference::Dark,
        Density::Compact,
        OcrSettings::new(OcrProvider::DeepInfra, SUPPORTED_OCR_MODELS[1].1, 3, 17).unwrap(),
    )
}

// Hàm `absent_preferences_load_defaults_without_writing_or_touching_credentials` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `absent_preferences_load_defaults_without_writing_or_touching_credentials` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn absent_preferences_load_defaults_without_writing_or_touching_credentials() {
    let fixture = Fixture::new();
    let loaded = fixture.store.load().unwrap();
    assert_eq!(loaded.settings(), &AppSettings::default());
    assert_eq!(loaded.credential_status(), CredentialStatus::Missing);
    assert!(!fixture.file().exists());
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
}

// Hàm `disk_round_trip_restores_appearance_and_ocr_together` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `disk_round_trip_restores_appearance_and_ocr_together` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn disk_round_trip_restores_appearance_and_ocr_together() {
    let fixture = Fixture::new();
    let expected = changed_settings();
    fixture
        .store
        .save(&expected, &SecretReplacement::new(NEW_KEY))
        .unwrap();
    let reopened = SettingsStore::new(
        fixture.dir.path().to_path_buf(),
        Arc::new(fixture.credentials.clone()),
    );
    let loaded = reopened.load().unwrap();
    assert_eq!(loaded.settings(), &expected);
    assert_eq!(loaded.credential_status(), CredentialStatus::Configured);
}

// Hàm `empty_replacement_retains_old_reference_and_does_not_access_vault_on_save` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `empty_replacement_retains_old_reference_and_does_not_access_vault_on_save` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn empty_replacement_retains_old_reference_and_does_not_access_vault_on_save() {
    let fixture = Fixture::new();
    fixture.seed();
    let old_ref = fixture
        .store
        .load()
        .unwrap()
        .credential_ref()
        .unwrap()
        .to_owned();
    fixture.credentials.0.lock().unwrap().calls.clear();
    fixture
        .store
        .save(&changed_settings(), &SecretReplacement::new(""))
        .unwrap();
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
    let restored = fixture.store.load().unwrap();
    assert_eq!(restored.credential_ref(), Some(old_ref.as_str()));
    assert_eq!(
        fixture
            .credentials
            .0
            .lock()
            .unwrap()
            .keys
            .get(&old_ref)
            .map(String::as_str),
        Some(OLD_KEY)
    );
}

// Hàm `preferences_and_debug_never_contain_secret_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `preferences_and_debug_never_contain_secret_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn preferences_and_debug_never_contain_secret_text() {
    let fixture = Fixture::new();
    let replacement = SecretReplacement::new(NEW_KEY);
    fixture
        .store
        .save(&changed_settings(), &replacement)
        .unwrap();
    let loaded = fixture.store.load().unwrap();
    let mut draft = SettingsDraft::from(loaded.settings());
    draft.set_api_key(NEW_KEY);
    for text in [
        fs::read_to_string(fixture.file()).unwrap(),
        format!("{replacement:?}"),
        format!("{loaded:?}"),
        format!("{draft:?}"),
    ] {
        assert!(!text.contains(NEW_KEY));
    }
}

// Hàm `failed_credential_write_leaves_existing_file_and_key_intact` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `failed_credential_write_leaves_existing_file_and_key_intact` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn failed_credential_write_leaves_existing_file_and_key_intact() {
    let fixture = Fixture::new();
    fixture.seed();
    let before = fs::read(fixture.file()).unwrap();
    let keys = fixture.credentials.0.lock().unwrap().keys.clone();
    fixture.credentials.0.lock().unwrap().fail_put = true;
    let error = fixture
        .store
        .save(&changed_settings(), &SecretReplacement::new(NEW_KEY))
        .unwrap_err();
    assert!(!format!("{error:?} {error}").contains(NEW_KEY));
    assert_eq!(fs::read(fixture.file()).unwrap(), before);
    assert_eq!(fixture.credentials.0.lock().unwrap().keys, keys);
}

// Hàm `failed_file_commit_cleans_new_key_but_keeps_old_file_and_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `failed_file_commit_cleans_new_key_but_keeps_old_file_and_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn failed_file_commit_cleans_new_key_but_keeps_old_file_and_key() {
    let fixture = Fixture::new();
    fixture.seed();
    let before = fs::read(fixture.file()).unwrap();
    let keys = fixture.credentials.0.lock().unwrap().keys.clone();
    // Test-only fault at the real store's final replacement boundary, after credential put.
    fixture.store.fail_next_commit_for_test();
    assert!(
        fixture
            .store
            .save(&changed_settings(), &SecretReplacement::new(NEW_KEY))
            .is_err()
    );
    assert_eq!(fs::read(fixture.file()).unwrap(), before);
    let state = fixture.credentials.0.lock().unwrap();
    assert_eq!(state.keys, keys);
    assert_eq!(state.calls, ["put", "delete"]);
}

// Hàm `successful_replacement_commits_new_reference_and_removes_old_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `successful_replacement_commits_new_reference_and_removes_old_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn successful_replacement_commits_new_reference_and_removes_old_key() {
    let fixture = Fixture::new();
    fixture.seed();
    let old_ref = fixture
        .store
        .load()
        .unwrap()
        .credential_ref()
        .unwrap()
        .to_owned();
    let report = fixture
        .store
        .save(&changed_settings(), &SecretReplacement::new(NEW_KEY))
        .unwrap();
    assert!(report.cleanup_warning().is_none());
    let loaded = fixture.store.load().unwrap();
    let new_ref = loaded.credential_ref().unwrap();
    assert_ne!(new_ref, old_ref);
    let state = fixture.credentials.0.lock().unwrap();
    assert_eq!(state.keys.len(), 1);
    assert_eq!(state.keys.get(new_ref).map(String::as_str), Some(NEW_KEY));
}

// Hàm `cleanup_error_after_commit_is_warning_not_failed_save` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cleanup_error_after_commit_is_warning_not_failed_save` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn cleanup_error_after_commit_is_warning_not_failed_save() {
    let fixture = Fixture::new();
    fixture.seed();
    fixture.credentials.0.lock().unwrap().fail_delete = true;
    let report = fixture
        .store
        .save(&changed_settings(), &SecretReplacement::new(NEW_KEY))
        .unwrap();
    assert!(report.cleanup_warning().is_some());
    let loaded = fixture.store.load().unwrap();
    assert_eq!(loaded.settings(), &changed_settings());
    assert_eq!(loaded.credential_status(), CredentialStatus::Configured);
}

// Hàm `dangling_reference_is_missing_not_configured` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `dangling_reference_is_missing_not_configured` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn dangling_reference_is_missing_not_configured() {
    let fixture = Fixture::new();
    fixture.seed();
    fixture.credentials.0.lock().unwrap().keys.clear();
    assert_eq!(
        fixture.store.load().unwrap().credential_status(),
        CredentialStatus::Missing
    );
}

// Hàm `locked_vault_does_not_prevent_loading_or_saving_nonsecret_settings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `locked_vault_does_not_prevent_loading_or_saving_nonsecret_settings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn locked_vault_does_not_prevent_loading_or_saving_nonsecret_settings() {
    let fixture = Fixture::new();
    fixture.seed();
    fixture.credentials.0.lock().unwrap().fail_read = true;
    let loaded = fixture.store.load().unwrap();
    assert_eq!(loaded.credential_status(), CredentialStatus::Unavailable);
    assert_eq!(loaded.settings(), &AppSettings::default());
    fixture.credentials.0.lock().unwrap().calls.clear();
    fixture
        .store
        .save(&changed_settings(), &SecretReplacement::new(""))
        .unwrap();
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
    assert_eq!(
        fixture.store.load().unwrap().settings(),
        &changed_settings()
    );
}

// Hàm `legacy_ocr_is_loaded_without_writes_and_migrated_only_on_apply` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `legacy_ocr_is_loaded_without_writes_and_migrated_only_on_apply` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn legacy_ocr_is_loaded_without_writes_and_migrated_only_on_apply() {
    let fixture = Fixture::new();
    fixture.write_legacy();
    let old_bytes = fs::read(fixture.dir.path().join("ocr.json")).unwrap();
    let loaded = fixture.store.load().unwrap();
    assert!(loaded.needs_migration());
    assert_eq!(loaded.settings().theme(), ThemePreference::Auto);
    assert_eq!(loaded.settings().density(), Density::Spacious);
    assert_eq!(loaded.settings().ocr().model(), "mô-hình-ễ-😀");
    assert_eq!(loaded.credential_status(), CredentialStatus::Configured);
    assert!(!fixture.file().exists());
    fixture.credentials.0.lock().unwrap().calls.clear();
    fixture
        .store
        .save(loaded.settings(), &SecretReplacement::new(""))
        .unwrap();
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
    let migrated = fixture.store.load().unwrap();
    assert!(!migrated.needs_migration());
    assert_eq!(migrated.credential_ref(), Some("legacy-key"));
    assert_eq!(migrated.settings(), loaded.settings());
    assert_eq!(
        fs::read(fixture.dir.path().join("ocr.json")).unwrap(),
        old_bytes
    );
}

// Hàm `current_file_has_precedence_over_legacy_ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `current_file_has_precedence_over_legacy_ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn current_file_has_precedence_over_legacy_ocr() {
    let fixture = Fixture::new();
    fixture.write_legacy();
    fixture
        .store
        .save(&changed_settings(), &SecretReplacement::new(""))
        .unwrap();
    assert_eq!(
        fixture.store.load().unwrap().settings(),
        &changed_settings()
    );
}

// Hàm `corrupt_or_future_current_file_is_not_replaced_or_hidden_by_legacy` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `corrupt_or_future_current_file_is_not_replaced_or_hidden_by_legacy` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn corrupt_or_future_current_file_is_not_replaced_or_hidden_by_legacy() {
    for contents in ["{broken-json", r#"{"version":999}"#] {
        let fixture = Fixture::new();
        fixture.write_legacy();
        fs::write(fixture.file(), contents).unwrap();
        assert!(fixture.store.load().is_err());
        assert!(
            fixture
                .store
                .save(&changed_settings(), &SecretReplacement::new(NEW_KEY))
                .is_err()
        );
        assert_eq!(fs::read_to_string(fixture.file()).unwrap(), contents);
        assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
    }
}

// Hàm `corrupt_legacy_file_cannot_be_silently_overwritten` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `corrupt_legacy_file_cannot_be_silently_overwritten` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn corrupt_legacy_file_cannot_be_silently_overwritten() {
    let fixture = Fixture::new();
    fs::write(fixture.dir.path().join("ocr.json"), "{broken-json").unwrap();
    assert!(fixture.store.load().is_err());
    assert!(
        fixture
            .store
            .save(&changed_settings(), &SecretReplacement::new(""))
            .is_err()
    );
    assert!(!fixture.file().exists());
}

// Hàm `draft_rejects_invalid_queue_limits_before_persistence` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `draft_rejects_invalid_queue_limits_before_persistence` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn draft_rejects_invalid_queue_limits_before_persistence() {
    for input in ["", "0", "-1", "1.5", "184467440737095516160000", "ễ😀"] {
        let mut draft = SettingsDraft::from(&AppSettings::default());
        draft.set_concurrency(input);
        assert!(draft.validate().is_err(), "concurrency accepted {input:?}");
        draft.set_concurrency("2");
        draft.set_requests_per_minute(input);
        assert!(draft.validate().is_err(), "rate accepted {input:?}");
    }
}

// Hàm `draft_rejects_unsupported_provider_and_blank_model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `draft_rejects_unsupported_provider_and_blank_model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn draft_rejects_unsupported_provider_and_blank_model() {
    let mut draft = SettingsDraft::from(&AppSettings::default());
    draft.set_provider(OcrProvider::OpenRouter);
    assert!(draft.validate().is_err());
    draft.set_provider(OcrProvider::DeepInfra);
    draft.set_model(" \n\t ");
    assert!(draft.validate().is_err());
}

// Hàm `api_key_setting_value_is_a_stable_two_times_length_mask` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `api_key_setting_value_is_a_stable_two_times_length_mask` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn api_key_setting_value_is_a_stable_two_times_length_mask() {
    let mut draft = SettingsDraft::from(&AppSettings::default());

    draft.set_api_key_input(NEW_KEY);
    let mask = draft.api_key_display().to_owned();

    assert_eq!(mask.chars().count(), NEW_KEY.chars().count() * 2);
    assert_ne!(mask, NEW_KEY);
    assert!(!mask.contains(NEW_KEY));
    assert_eq!(draft.api_key_display(), mask);
}

// Hàm `reentering_the_api_key_mask_does_not_replace_the_secret` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `reentering_the_api_key_mask_does_not_replace_the_secret` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn reentering_the_api_key_mask_does_not_replace_the_secret() {
    let mut draft = SettingsDraft::from(&AppSettings::default());

    draft.set_api_key_input(NEW_KEY);
    let mask = draft.api_key_display().to_owned();
    draft.set_api_key_input(&mask);

    assert!(!draft.api_key_replacement_is_empty());
    assert_eq!(draft.api_key_display(), mask);
}

// Hàm `click_label` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `click_label` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn click_label(window: &mut Window, label: &str, cx: &mut App) {
    let position = window.find_by_label(label).bounds().center();
    window.pointer_move(position, None, cx);
    window.pointer_down(position, MouseButton::Left, cx);
    window.pointer_up(position, MouseButton::Left, cx);
    window.render_frame(cx);
}

// Hàm `focus_input` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `focus_input` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn focus_input(window: &mut Window, label: &'static str, cx: &mut App) {
    let (group, item) = match label {
        "API key" => ("group-0", "item-2"),
        "Concurrency" => ("group-1", "item-0"),
        "Requests/phút" => ("group-1", "item-1"),
        _ => panic!("unknown OCR setting field: {label}"),
    };
    let input_position = {
        let mut settings = window.within("app-settings-view");
        let mut group = settings.within(group);
        let mut item = group.within(item);
        let field = item.within("field");
        field.find_by_label(label).bounds().center()
    };
    window.pointer_move(input_position, None, cx);
    window.pointer_down(input_position, MouseButton::Left, cx);
    window.pointer_up(input_position, MouseButton::Left, cx);
    if label != "API key" {
        window.press(
            if cfg!(target_os = "macos") {
                "cmd-a"
            } else {
                "ctrl-a"
            },
            cx,
        );
    }
    window.render_frame(cx);
    if label == "API key" {
        assert_eq!(window.find_by_label(label).focused(), Some(true));
    } else {
        assert!(
            window.focused_input(cx).is_some(),
            "numeric SettingField should focus its editable inner input"
        );
    }
}

// Hàm `open_settings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `open_settings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
async fn open_settings(
    cx: &mut TestAppContext,
    fixture: &Fixture,
) -> (gpui_kit::AnyWindowHandle, Entity<AppShell>) {
    cx.update(|cx| {
        init(cx);
        install_settings_store(fixture.store.clone(), cx);
    });
    let task = cx.update(open_app_window);
    drop(task);
    cx.run_until_parked();
    let handle = cx.update(|cx| cx.windows()[0]);
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        settings_controller(cx).read(cx).apply_state() == ApplyState::Ready
    })
    .await;
    let view = handle
        .downcast::<Root>()
        .unwrap()
        .read_with(cx, |root, _| {
            root.view().clone().downcast::<AppShell>().unwrap()
        })
        .unwrap();
    cx.simulate_window_resize(handle, size(px(1200.), px(900.)));
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click("app-settings", cx);
        window.render_frame(cx);
    })
    .unwrap();
    (handle, view)
}

// Hàm `appearance_and_ocr_draft_share_one_apply_and_survive_navigation` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `appearance_and_ocr_draft_share_one_apply_and_survive_navigation` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
async fn appearance_and_ocr_draft_share_one_apply_and_survive_navigation(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    let (handle, view) = open_settings(cx, &fixture).await;
    let before_mode = cx.update(|cx| cx.theme().mode);
    let controller = cx.update(|cx| settings_controller(cx));
    cx.update_window(handle, |_, window, cx| {
        click_label(window, "Chủ đề: Tự động (hệ thống)", cx);
        click_label(window, "Tối", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        click_label(window, "Mật độ: Thoáng", cx);
        click_label(window, "Compact", cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let page = window
            .within("app-settings-view")
            .find_by_label("OCR")
            .bounds()
            .center();
        window.pointer_down(page, MouseButton::Left, cx);
        window.pointer_up(page, MouseButton::Left, cx);
        window.render_frame(cx);
        focus_input(window, "Concurrency", cx);
        window.input("3", cx);
    })
    .unwrap();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        focus_input(window, "Requests/phút", cx);
        window.input("17", cx);
    })
    .unwrap();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let navigation = window
            .within("app-sidebar")
            .find_by_label("OCR")
            .bounds()
            .center();
        window.pointer_move(navigation, None, cx);
        window.pointer_down(navigation, MouseButton::Left, cx);
        window.pointer_up(navigation, MouseButton::Left, cx);
        window.render_frame(cx);
        window.click("app-settings", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.update(|cx| {
        assert_eq!(settings_controller(cx).entity_id(), controller.entity_id());
        let state = controller.read(cx);
        assert_eq!(state.draft().theme(), ThemePreference::Dark);
        assert_eq!(state.draft().density(), Density::Compact);
        assert_eq!(state.draft().concurrency(), "3");
        assert_eq!(AppSettings::global(cx), &AppSettings::default());
        assert_eq!(state.revision(), 0);
        assert_eq!(cx.theme().mode, before_mode);
    });
    assert!(!fixture.file().exists());
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
    view.read_with(cx, |shell, _| {
        assert_eq!(shell.screen(), AppScreen::Settings)
    });
    cx.update_window(handle, |_, window, cx| {
        assert_eq!(window.find_all("settings-apply").len(), 1);
        window.click("settings-apply", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        controller.read(cx).apply_state() == ApplyState::Saved
    })
    .await;
    cx.update(|cx| {
        let state = controller.read(cx);
        assert_eq!(state.revision(), 1);
        assert_eq!(AppSettings::global(cx).theme(), ThemePreference::Dark);
        assert_eq!(AppSettings::global(cx).density(), Density::Compact);
        assert_eq!(
            AppSettings::global(cx)
                .ocr()
                .queue_config()
                .max_concurrent_requests(),
            3
        );
        assert_eq!(
            AppSettings::global(cx).ocr().queue_config().requests_per_minute(),
            17
        );
        assert_eq!(cx.theme().mode, ThemeMode::Dark);
        assert_eq!(fixture.store.load().unwrap().settings(), AppSettings::global(cx));
    });
}

// Hàm `model_dropdown_and_masked_key_apply_without_claiming_a_service_update` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `model_dropdown_and_masked_key_apply_without_claiming_a_service_update` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
async fn model_dropdown_and_masked_key_apply_without_claiming_a_service_update(
    cx: &mut TestAppContext,
) {
    let fixture = Fixture::new();
    let (handle, _) = open_settings(cx, &fixture).await;
    let (next_label, next_model) = SUPPORTED_OCR_MODELS[1];
    cx.update_window(handle, |_, window, cx| {
        let page = window
            .within("app-settings-view")
            .find_by_label("OCR")
            .bounds()
            .center();
        window.pointer_down(page, MouseButton::Left, cx);
        window.pointer_up(page, MouseButton::Left, cx);
        window.render_frame(cx);
        window.click("ocr-provider-openrouter", cx);
        window.render_frame(cx);
        click_label(window, &format!("Model: {}", SUPPORTED_OCR_MODELS[0].0), cx);
        click_label(window, next_label, cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        focus_input(window, "API key", cx);
        let focused = window.focused_input(cx).expect("API key should stay focused");
        let input = focused.as_input().expect("API key should use InputState");
        assert!(input.read(cx).is_editable());
        input.update(cx, |state, cx| state.replace_all(NEW_KEY, window, cx));
    })
    .unwrap();
    cx.run_until_parked();
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        let secret = window.find_by_label("API key");
        assert_ne!(secret.value(), Some(NEW_KEY));
        assert_eq!(
            secret.value().map(str::chars).map(Iterator::count),
            Some(NEW_KEY.chars().count() * 2)
        );
        assert!(!format!("{:?}", settings_controller(cx).read(cx).draft()).contains(NEW_KEY));
        assert_eq!(
            window
                .find_by_label(&format!("Model: {next_label}"))
                .label(),
            Some(format!("Model: {next_label}").as_str())
        );
        let state = settings_controller(cx);
        assert_eq!(state.read(cx).draft().provider(), OcrProvider::DeepInfra);
        assert_eq!(
            AppSettings::global(cx).ocr().model(),
            DEFAULT_DEEPINFRA_MODEL
        );
        window.click("settings-apply", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        settings_controller(cx).read(cx).apply_state() == ApplyState::Saved
    })
    .await;
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find_by_label("API key").value(), Some(""));
        assert!(
            settings_controller(cx)
                .read(cx)
                .draft()
                .api_key_display()
                .is_empty()
        );
        assert_eq!(
            AppSettings::global(cx).ocr().model(),
            next_model
        );
        assert!(!format!("{:?}", settings_controller(cx).read(cx).draft()).contains(NEW_KEY));
    })
    .unwrap();
    assert_eq!(
        fixture.store.load().unwrap().settings().ocr().model(),
        next_model
    );
    assert!(
        !fs::read_to_string(fixture.file())
            .unwrap()
            .contains(NEW_KEY)
    );
}

// Hàm `failed_apply_preserves_active_revision_and_draft_for_retry` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `failed_apply_preserves_active_revision_and_draft_for_retry` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
async fn failed_apply_preserves_active_revision_and_draft_for_retry(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    fixture.seed();
    let original = fs::read(fixture.file()).unwrap();
    let (handle, _) = open_settings(cx, &fixture).await;
    let revision = cx.update(|cx| settings_controller(cx).read(cx).revision());
    fixture.store.fail_next_commit_for_test();
    cx.update_window(handle, |_, window, cx| {
        click_label(window, "Chủ đề: Tự động (hệ thống)", cx);
        click_label(window, "Tối", cx);
        window.click("settings-apply", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        settings_controller(cx).read(cx).apply_state() == ApplyState::Failed
    })
    .await;
    cx.update(|cx| {
        let entity = settings_controller(cx);
        let state = entity.read(cx);
        assert_eq!(state.revision(), revision);
        assert_eq!(AppSettings::global(cx), &AppSettings::default());
        assert_eq!(state.draft().theme(), ThemePreference::Dark);
    });
    assert_eq!(fs::read(fixture.file()).unwrap(), original);
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        window.click("settings-apply", cx);
    })
    .unwrap();
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        settings_controller(cx).read(cx).apply_state() == ApplyState::Saved
    })
    .await;
    assert_eq!(
        fixture.store.load().unwrap().settings().theme(),
        ThemePreference::Dark
    );
}

// Hàm `pending_apply_rejects_duplicate_submit_and_field_edits` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `pending_apply_rejects_duplicate_submit_and_field_edits` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
async fn pending_apply_rejects_duplicate_submit_and_field_edits(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    let (handle, _) = open_settings(cx, &fixture).await;
    // Test-only gate pauses the real store before replacement. Dropping it must release
    // any waiting worker even if an assertion fails, so this test cannot strand a task.
    let gate = fixture.store.pause_next_commit_for_test();
    cx.update_window(handle, |_, window, cx| {
        click_label(window, "Chủ đề: Tự động (hệ thống)", cx);
        click_label(window, "Tối", cx);
        window.click("settings-apply", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        gate.is_waiting() && settings_controller(cx).read(cx).apply_state() == ApplyState::Applying
    })
    .await;
    cx.update_window(handle, |_, window, cx| {
        window.render_frame(cx);
        assert_eq!(window.find("settings-apply").disabled(), Some(true));
        window.click("settings-apply", cx);
        click_label(window, "Chủ đề: Tối", cx);
        window.press("up", cx);
        window.press("enter", cx);
        window.render_frame(cx);
        let entity = settings_controller(cx);
        let state = entity.read(cx);
        assert_eq!(state.draft().theme(), ThemePreference::Dark);
        assert_eq!(AppSettings::global(cx), &AppSettings::default());
        assert_eq!(state.revision(), 0);
    })
    .unwrap();
    gate.release();
    cx.wait_for(handle, Duration::from_secs(2), |_, cx| {
        settings_controller(cx).read(cx).apply_state() == ApplyState::Saved
    })
    .await;
    cx.run_until_parked();
    cx.update(|cx| {
        let entity = settings_controller(cx);
        assert_eq!(entity.read(cx).revision(), 1);
        assert_eq!(AppSettings::global(cx).theme(), ThemePreference::Dark);
    });
    assert_eq!(
        fixture.store.load().unwrap().settings().theme(),
        ThemePreference::Dark
    );
}

// Hàm `invalid_input_apply_keeps_active_and_does_not_write` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `invalid_input_apply_keeps_active_and_does_not_write` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
async fn invalid_input_apply_keeps_active_and_does_not_write(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    let (handle, _) = open_settings(cx, &fixture).await;
    cx.update_window(handle, |_, window, cx| {
        let page = window
            .within("app-settings-view")
            .find_by_label("OCR")
            .bounds()
            .center();
        window.pointer_down(page, MouseButton::Left, cx);
        window.pointer_up(page, MouseButton::Left, cx);
        window.render_frame(cx);
        focus_input(window, "Concurrency", cx);
    })
    .unwrap();
    cx.simulate_input(handle, "0");
    cx.update_window(handle, |_, window, cx| {
        window.click("settings-apply", cx);
        window.render_frame(cx);
    })
    .unwrap();
    cx.run_until_parked();
    cx.update(|cx| {
        let entity = settings_controller(cx);
        let state = entity.read(cx);
        assert_eq!(AppSettings::global(cx), &AppSettings::default());
        assert_eq!(state.revision(), 0);
        assert_eq!(state.draft().concurrency(), "0");
    });
    assert!(!fixture.file().exists());
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
}

// Hàm `unchanged_apply_does_not_write_or_increment_revision` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `unchanged_apply_does_not_write_or_increment_revision` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[gpui_kit::test]
async fn unchanged_apply_does_not_write_or_increment_revision(cx: &mut TestAppContext) {
    let fixture = Fixture::new();
    fixture.seed();
    let original = fs::read(fixture.file()).unwrap();
    let (handle, _) = open_settings(cx, &fixture).await;
    let revision = cx.update(|cx| settings_controller(cx).read(cx).revision());
    fixture.credentials.0.lock().unwrap().calls.clear();
    fixture.store.fail_next_commit_for_test();
    cx.update_window(handle, |_, window, cx| {
        window.click("settings-apply", cx);
        window.render_frame(cx);
        assert_eq!(settings_controller(cx).read(cx).revision(), revision);
        assert_eq!(
            settings_controller(cx).read(cx).apply_state(),
            ApplyState::Ready
        );
    })
    .unwrap();
    cx.run_until_parked();
    assert_eq!(fs::read(fixture.file()).unwrap(), original);
    assert!(fixture.credentials.0.lock().unwrap().calls.is_empty());
    // A no-op must not even consume the store's next-commit fault.
    assert!(
        fixture
            .store
            .save(&changed_settings(), &SecretReplacement::new(""))
            .is_err()
    );
}
