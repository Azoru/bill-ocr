use gpui_kit::WindowAppearance;
use gpui_kit::component::{
    Size, Theme, ThemeMode,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ThemePreference {
    Light,
    Dark,
    #[default]
    Auto,
}

// Khối `impl` liên kết hành vi của `ThemePreference` với các trait hoặc method được khai báo bên trong.
impl ThemePreference {
    /// Hằng `ALL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `ALL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const ALL: [Self; 3] = [Self::Light, Self::Dark, Self::Auto];

    /// Hàm `value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn value_key(self) -> &'static str {
        match self {
            Self::Light => "light",
            Self::Dark => "dark",
            Self::Auto => "auto",
        }
    }

    /// Hàm `label_vi` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `label_vi` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Light => "Sáng",
            Self::Dark => "Tối",
            Self::Auto => "Tự động (hệ thống)",
        }
    }

    /// Hàm `from_value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn from_value_key(key: &str) -> Self {
        match key {
            "light" => Self::Light,
            "dark" => Self::Dark,
            _ => Self::Auto,
        }
    }

    /// Hàm `resolved_mode` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `resolved_mode` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn resolved_mode(self, appearance: WindowAppearance) -> ThemeMode {
        match self {
            Self::Light => ThemeMode::Light,
            Self::Dark => ThemeMode::Dark,
            Self::Auto => ThemeMode::from(appearance),
        }
    }
}

/// Compact vs thoáng (B2). Default thoáng.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Density {
    Compact,
    #[default]
    Spacious,
}

// Khối `impl` liên kết hành vi của `Density` với các trait hoặc method được khai báo bên trong.
impl Density {
    /// Hằng `ALL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    /// Usage: đọc `ALL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub const ALL: [Self; 2] = [Self::Compact, Self::Spacious];

    /// Hàm `value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn value_key(self) -> &'static str {
        match self {
            Self::Compact => "compact",
            Self::Spacious => "spacious",
        }
    }

    /// Hàm `label_vi` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `label_vi` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn label_vi(self) -> &'static str {
        match self {
            Self::Compact => "Compact",
            Self::Spacious => "Thoáng",
        }
    }

    /// Hàm `from_value_key` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_value_key` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn from_value_key(key: &str) -> Self {
        match key {
            "compact" => Self::Compact,
            _ => Self::Spacious,
        }
    }

    /// Hàm `size` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `size` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn size(self) -> Size {
        match self {
            Self::Compact => Size::Small,
            Self::Spacious => Size::Medium,
        }
    }
}