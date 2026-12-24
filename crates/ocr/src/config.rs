//! Hợp đồng cấu hình provider OCR và các giới hạn mặc định của service. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use serde::{Deserialize, Deserializer, Serialize, de};

use crate::{DeepInfraConfig, QueueConfig, DEFAULT_DEEPINFRA_MODEL, DeepInfraError};

/// Enum `OcrProvider` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `OcrProvider` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum OcrProvider {
    DeepInfra,
    OpenRouter,
}

// Khối `impl` liên kết hành vi của `OcrProvider` với các trait hoặc method được khai báo bên trong.
impl OcrProvider {
    /// Hằng `fn` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `fn` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const fn is_supported(self) -> bool {
        matches!(self, Self::DeepInfra)
    }
}

/// Kiểu `OcrSettings` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrSettings` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct OcrSettings {
    provider: OcrProvider,
    model: String,
    concurrency: usize,
    requests_per_minute: usize,
}

// Khối `impl` liên kết hành vi của `OcrSettings` với các trait hoặc method được khai báo bên trong.
impl OcrSettings {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(
        provider: OcrProvider,
        model: impl Into<String>,
        concurrency: usize,
        requests_per_minute: usize,
    ) -> Result<Self, &'static str> {
        let model = model.into();
        if !provider.is_supported() {
            return Err("unsupported provider");
        }
        if model.trim().is_empty() {
            return Err("model must not be blank");
        }
        QueueConfig::new(concurrency, requests_per_minute)
            .map_err(|_| "queue limits must be positive")?;
        Ok(Self {
            provider,
            model,
            concurrency,
            requests_per_minute,
        })
    }

    /// Hàm `provider` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `provider` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn provider(&self) -> OcrProvider {
        self.provider
    }
    /// Hàm `model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn model(&self) -> &str {
        &self.model
    }
    /// Hàm `queue_config` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `queue_config` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn queue_config(&self) -> QueueConfig {
        QueueConfig::new(self.concurrency, self.requests_per_minute)
            .expect("settings limits are validated")
    }
}

// Khối `impl` liên kết hành vi của `OcrSettings` với các trait hoặc method được khai báo bên trong.
impl Default for OcrSettings {
    // Hàm `default` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `default` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn default() -> Self {
        Self::new(OcrProvider::DeepInfra, DEFAULT_DEEPINFRA_MODEL, 2, 10)
            .expect("defaults are valid")
    }
}

impl<'de> Deserialize<'de> for OcrSettings {
    // Hàm `deserialize` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `deserialize` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        // Kiểu `Fields` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
        // Usage: khởi tạo `Fields` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
        // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
        #[derive(Deserialize)]
        #[serde(deny_unknown_fields)]
        struct Fields {
            provider: OcrProvider,
            model: String,
            concurrency: usize,
            requests_per_minute: usize,
        }
        let fields = Fields::deserialize(deserializer)?;
        Self::new(
            fields.provider,
            fields.model,
            fields.concurrency,
            fields.requests_per_minute,
        )
        .map_err(de::Error::custom)
    }
}
