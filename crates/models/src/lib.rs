//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `models`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
mod recent_items;
pub use recent_items::RecentItems;
mod appearance;
pub use appearance::Density;
pub use appearance::ThemePreference;
