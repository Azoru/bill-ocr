//! Snapshot settings, draft chỉnh sửa và controller áp dụng settings tập trung. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::sync::Arc;

use gpui_kit::component::{
    Disableable as _, Sizable as _,
    button::{Button, ButtonVariants as _},
    setting::Settings,
    v_flex,
};
use gpui_kit::{
    App, AppContext as _, Context, Entity, Global, IntoElement, ParentElement as _, SharedString,
    Styled as _, Window, actions, div,
};
use ocr::{OcrProvider, OcrSettings};
use serde::{Deserialize, Serialize};

use crate::appearance::{Density, ThemePreference};
use crate::settings_store::{CredentialStatus, SecretReplacement, SettingsStore};

actions!(settings, [ApplySettings]);

/// Kiểu `AppSettings` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `AppSettings` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub(crate) struct AppSettings {
    pub(crate) theme: ThemePreference,
    pub(crate) density: Density,
    pub(crate) ocr: OcrSettings,
}

// Khối `impl` liên kết hành vi của `AppSettings` với các trait hoặc method được khai báo bên trong.
impl Global for AppSettings {}

// Khối `impl` liên kết hành vi của `AppSettings` với các trait hoặc method được khai báo bên trong.
impl AppSettings {
    /// Hàm `global` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `global` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn global(cx: &App) -> &Self {
        cx.try_global::<Self>().unwrap_or_else(|| {
            panic!("AppSettings global chưa được khởi tạo")
        })
    }

    /// Hàm `global_mut` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `global_mut` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn global_mut(cx: &mut App) -> &mut Self {
        cx.global_mut::<Self>()
    }

    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn new(theme: ThemePreference, density: Density, ocr: OcrSettings) -> Self {
        Self {
            theme,
            density,
            ocr,
        }
    }
    /// Hàm `theme` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `theme` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn theme(&self) -> ThemePreference {
        self.theme
    }
    /// Hàm `density` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `density` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn density(&self) -> Density {
        self.density
    }
    /// Hàm `ocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `ocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn ocr(&self) -> &OcrSettings {
        &self.ocr
    }
}

/// Kiểu `SettingsDraft` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `SettingsDraft` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug)]
pub(crate) struct SettingsDraft {
    theme: ThemePreference,
    density: Density,
    provider: OcrProvider,
    model: String,
    concurrency: String,
    requests_per_minute: String,
    api_key: SecretReplacement,
    api_key_mask: String,
}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<&AppSettings> for SettingsDraft {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(settings: &AppSettings) -> Self {
        let queue = settings.ocr().queue_config();
        Self {
            theme: settings.theme,
            density: settings.density,
            provider: settings.ocr().provider(),
            model: settings.ocr().model().into(),
            concurrency: queue.max_concurrent_requests().to_string(),
            requests_per_minute: queue.requests_per_minute().to_string(),
            api_key: SecretReplacement::default(),
            api_key_mask: String::new(),
        }
    }
}

// Khối `impl` liên kết hành vi của `SettingsDraft` với các trait hoặc method được khai báo bên trong.
impl SettingsDraft {
    /// Hàm `theme` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `theme` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn theme(&self) -> ThemePreference {
        self.theme
    }
    /// Hàm `density` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `density` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn density(&self) -> Density {
        self.density
    }
    /// Hàm `provider` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `provider` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn provider(&self) -> OcrProvider {
        self.provider
    }
    /// Hàm `model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn model(&self) -> &str {
        &self.model
    }
    /// Hàm `concurrency` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `concurrency` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn concurrency(&self) -> &str {
        &self.concurrency
    }
    /// Hàm `requests_per_minute` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `requests_per_minute` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn requests_per_minute(&self) -> &str {
        &self.requests_per_minute
    }
    /// Hàm `set_theme` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_theme` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_theme(&mut self, value: ThemePreference) {
        self.theme = value;
    }
    /// Hàm `set_density` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_density` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_density(&mut self, value: Density) {
        self.density = value;
    }
    /// Hàm `set_provider` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_provider` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn set_provider(&mut self, value: OcrProvider) {
        self.provider = value;
    }
    /// Hàm `set_model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_model(&mut self, value: &str) {
        self.model = value.into();
    }
    /// Hàm `set_concurrency` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_concurrency` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_concurrency(&mut self, value: &str) {
        self.concurrency = value.into();
    }
    /// Hàm `set_requests_per_minute` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_requests_per_minute` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_requests_per_minute(&mut self, value: &str) {
        self.requests_per_minute = value.into();
    }
    /// Hàm `set_api_key_input` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_api_key_input` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn set_api_key_input(&mut self, value: &str) {
        if !self.api_key.is_empty() && value == self.api_key_mask {
            return;
        }
        if value.is_empty() {
            self.api_key = SecretReplacement::default();
            self.api_key_mask.clear();
            return;
        }
        self.api_key = SecretReplacement::new(value);
        self.api_key_mask = Self::new_api_key_mask(value);
    }

    /// Hàm `set_api_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `set_api_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn set_api_key(&mut self, value: &str) {
        self.set_api_key_input(value);
    }

    /// Hàm `api_key_display` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `api_key_display` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn api_key_display(&self) -> &str {
        &self.api_key_mask
    }

    /// Hàm `api_key_replacement_is_empty` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `api_key_replacement_is_empty` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn api_key_replacement_is_empty(&self) -> bool {
        self.api_key.is_empty()
    }

    // Hàm `new_api_key_mask` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new_api_key_mask` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new_api_key_mask(secret: &str) -> String {
        let length = secret.chars().count() * 2;
        if length == 0 {
            return String::new();
        }
        loop {
            let mask = uuid::Uuid::new_v4().simple().to_string();
            let mask: String = mask.chars().cycle().take(length).collect();
            if mask != secret && !mask.contains(secret) {
                return mask;
            }
        }
    }

    /// Hàm `validate` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `validate` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn validate(&self) -> Result<AppSettings, &'static str> {
        let concurrency = self
            .concurrency()
            .parse::<usize>()
            .map_err(|_| "Concurrency phải là số nguyên dương")?;
        let rate = self
            .requests_per_minute()
            .parse::<usize>()
            .map_err(|_| "Requests/phút phải là số nguyên dương")?;
        let ocr = OcrSettings::new(self.provider, self.model.clone(), concurrency, rate)
            .map_err(|_| "Provider, model hoặc giới hạn OCR không hợp lệ")?;
        Ok(AppSettings::new(self.theme, self.density, ocr))
    }
}

/// Enum `ApplyState` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `ApplyState` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum ApplyState {
    Loading,
    Ready,
    Applying,
    Saved,
    Failed,
}

/// Kiểu `SettingsController` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `SettingsController` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) struct SettingsController {
    draft: SettingsDraft,
    revision: u64,
    state: ApplyState,
    load_failed: bool,
    needs_migration: bool,
    credential_status: CredentialStatus,
    message: SharedString,
    store: Result<Arc<SettingsStore>, &'static str>,
}

// Kiểu `SettingsGlobal` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `SettingsGlobal` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct SettingsGlobal(Entity<SettingsController>);
// Khối `impl` liên kết hành vi của `SettingsGlobal` với các trait hoặc method được khai báo bên trong.
impl Global for SettingsGlobal {}
// Kiểu `StoreGlobal` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `StoreGlobal` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct StoreGlobal(Arc<SettingsStore>);
// Khối `impl` liên kết hành vi của `StoreGlobal` với các trait hoặc method được khai báo bên trong.
impl Global for StoreGlobal {}

/// Hàm `install_settings_store` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `install_settings_store` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[cfg(test)]
pub(crate) fn install_settings_store(store: Arc<SettingsStore>, cx: &mut App) {
    cx.set_global(StoreGlobal(store));
}

/// Hàm `settings_controller` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `settings_controller` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) fn settings_controller(cx: &App) -> Entity<SettingsController> {
    cx.global::<SettingsGlobal>().0.clone()
}

/// Hàm `initialize_settings` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `initialize_settings` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) fn initialize_settings(window: &mut Window, cx: &mut App) {
    if cx.has_global::<SettingsGlobal>() {
        return;
    }
    if !cx.has_global::<AppSettings>() {
        cx.set_global(AppSettings::default());
    }
    let store = cx
        .try_global::<StoreGlobal>()
        .map(|store| Ok(store.0.clone()))
        .unwrap_or_else(|| SettingsStore::system().map(Arc::new));
    let entity = cx.new(|cx| SettingsController::new(store, window, cx));
    cx.set_global(SettingsGlobal(entity));
}

// Khối `impl` liên kết hành vi của `SettingsController` với các trait hoặc method được khai báo bên trong.
impl SettingsController {
    // Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new(
        store: Result<Arc<SettingsStore>, &'static str>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let draft = SettingsDraft::from(AppSettings::global(cx));
        let load_store = store.clone();
        let handle = window.window_handle();
        cx.spawn(async move |this, cx| {
            let result = cx
                .background_executor()
                .spawn(async move { load_store.and_then(|store| store.load()) })
                .await;
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(loaded) => {
                            *AppSettings::global_mut(cx) = loaded.settings().clone();
                            this.draft = SettingsDraft::from(AppSettings::global(cx));
                            this.needs_migration = loaded.needs_migration();
                            this.credential_status = loaded.credential_status();
                            this.state = ApplyState::Ready;
                            this.message = this.credential_status.message().into();
                            let settings = AppSettings::global(cx).clone();
                            Self::apply_appearance(&settings, window, cx);
                        }
                        Err(error) => {
                            this.load_failed = true;
                            this.state = ApplyState::Failed;
                            this.message = error.into();
                        }
                    }
                    cx.notify();
                    cx.refresh_windows();
                });
            });
        })
        .detach();
        Self {
            draft,
            revision: 0,
            state: ApplyState::Loading,
            load_failed: false,
            needs_migration: false,
            credential_status: CredentialStatus::Missing,
            message: "Đang tải cấu hình…".into(),
            store,
        }
    }

    // Hàm `apply_appearance` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `apply_appearance` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn apply_appearance(settings: &AppSettings, window: &mut Window, cx: &mut App) {
        gpui_kit::component::Theme::change(
            settings.theme.resolved_mode(window.appearance()),
            Some(window),
            cx,
        );
    }
    /// Hàm `draft` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `draft` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn draft(&self) -> &SettingsDraft {
        &self.draft
    }
    /// Hàm `revision` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `revision` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[cfg(test)]
    pub(crate) fn revision(&self) -> u64 {
        self.revision
    }
    /// Hàm `apply_state` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `apply_state` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn apply_state(&self) -> ApplyState {
        self.state
    }
    /// Hàm `disabled` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `disabled` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn disabled(&self) -> bool {
        self.load_failed
            || matches!(
                self.apply_state(),
                ApplyState::Loading | ApplyState::Applying
            )
    }
    /// Hàm `edit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `edit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn edit(&mut self, edit: impl FnOnce(&mut SettingsDraft), cx: &mut Context<Self>) {
        if self.disabled() {
            return;
        }
        edit(&mut self.draft);
        self.state = ApplyState::Ready;
        self.message = self.credential_status.message().into();
        cx.notify();
        cx.refresh_windows();
    }

    /// Hàm `apply` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `apply` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub(crate) fn apply(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.disabled() {
            return;
        }
        let candidate = match self.draft.validate() {
            Ok(candidate) => candidate,
            Err(error) => {
                self.state = ApplyState::Failed;
                self.message = error.into();
                cx.notify();
                cx.refresh_windows();
                return;
            }
        };
        if candidate == *AppSettings::global(cx)
            && self.draft.api_key.is_empty()
            && !self.needs_migration
        {
            return;
        }
        let store = match &self.store {
            Ok(store) => store.clone(),
            Err(_) => return,
        };
        let replacement = self.draft.api_key.clone();
        self.state = ApplyState::Applying;
        self.message = "Đang lưu cấu hình…".into();
        cx.notify();
        cx.refresh_windows();
        let handle = window.window_handle();
        // A one-shot commit must finish even after navigation; the global retains this owner.
        cx.spawn(async move |this, cx| {
            #[cfg(test)]
            store.wait_for_commit_for_test().await;
            let saved = candidate.clone();
            let result = cx
                .background_executor()
                .spawn(async move { store.save(&saved, &replacement) })
                .await;
            let _ = handle.update(cx, |_, window, cx| {
                let _ = this.update(cx, |this, cx| {
                    match result {
                        Ok(report) => {
                            *AppSettings::global_mut(cx) = candidate;
                            this.revision += 1;
                            this.needs_migration = false;
                            if report.replaced_key() {
                                this.credential_status = CredentialStatus::Configured;
                            }
                            this.draft.api_key = SecretReplacement::default();
                            this.draft.api_key_mask.clear();
                            this.state = ApplyState::Saved;
                            this.message = report
                                .cleanup_warning()
                                .unwrap_or("Đã lưu và áp dụng cấu hình ứng dụng")
                                .into();
                            let settings = AppSettings::global(cx).clone();
                            Self::apply_appearance(&settings, window, cx);
                        }
                        Err(error) => {
                            this.state = ApplyState::Failed;
                            this.message = error.into();
                        }
                    }
                    cx.notify();
                    cx.refresh_windows();
                });
            });
        })
        .detach();
    }
}

/// Hàm `settings_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `settings_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub(crate) fn settings_page(cx: &App) -> impl IntoElement {
    let entity = settings_controller(cx);
    let controller = entity.read(cx);
    let disabled = controller.disabled();
    let message = controller.message.clone();
    v_flex()
        .size_full()
        .min_h_0()
        .min_w_0()
        .child(
            div().flex_1().min_h_0().min_w_0().child(
                Settings::new("app-settings-view")
                    .searchable(false)
                    .with_size(AppSettings::global(cx).density.size())
                    .page(crate::appearance::page(cx))
                    .page(crate::ocr_settings::page(cx)),
            ),
        )
        .child(
            v_flex().flex_shrink_0().p_3().gap_2().child(message).child(
                Button::new("settings-apply")
                    .primary()
                    .label("Apply")
                    .disabled(disabled)
                    .on_click(|_, window, cx| {
                        settings_controller(cx).update(cx, |this, cx| this.apply(window, cx));
                    }),
            ),
        )
}
