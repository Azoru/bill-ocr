//! Public boundary của crate và nơi re-export các API mà crate khác được phép dùng. Crate liên quan: `app_assets`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
pub mod app_assets;
/// Module `app_icon` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
pub mod app_icon;

pub use app_assets::AppAssets;
pub use app_icon::{AppIcon, AppLogo, IconName, IconVariant};
