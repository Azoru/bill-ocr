# Figma → GPUI Kit theme mapping

Nguồn thiết kế: file OptiScan trên Figma, chỉ đọc. File không có variable collection, mode hoặc alias cục bộ; màu được gán trực tiếp vào fill/stroke của node. Hai mode sáng/tối được thể hiện bằng hai frame trong cùng page.

## Quy ước triển khai

- Theme runtime được nhúng trong binary từ `assets/themes/app.json` bằng `rust-embed` với `debug-embed`.
- Mỗi mode được lưu thành một `ThemeConfig` trong `ThemeSet`: `light` và `dark`.
- Giá trị màu được giải trực tiếp thành chuỗi hex trong JSON theme; code Rust không chứa mã màu.
- Màu status được tách theo vai trò: `*.background` là surface, `*.foreground` là text, còn màu mạnh dùng chart semantic token.
- Các trường hợp Figma không có key GPUI Kit tương ứng hoặc mapping chỉ chắc chắn trung bình trở xuống dùng `AppThemeColorRole`; resolver đọc giá trị hiện hành qua `cx.theme()`.

## Mapping theo vai trò

| Vai trò Figma | Key GPUI Kit / resolver | Độ chắc chắn | Ghi chú |
|---|---|---:|---|
| App/page background | `background` | Cao | Nền chính của hai mode |
| Default text | `foreground` | Cao | Màu chữ mặc định |
| Border/divider | `border` | Cao | Viền chung và viền control |
| Primary surface | `primary.background` | Cao | Nút và điểm nhấn chính |
| Primary text | `primary.foreground` | Cao | Chữ trên primary surface |
| Primary hover | `primary.hover.background` | Cao | Trạng thái hover |
| Success surface | `success.background` | Cao | Status surface |
| Success text | `success.foreground` | Cao | Status foreground |
| Success strong | `chart.bullish` qua `AppThemeColorRole::StatusSuccessStrong` | Trung bình | Không có key strong riêng trong GPUI Kit |
| Warning surface | `warning.background` | Cao | Status surface |
| Warning text | `warning.foreground` | Cao | Status foreground |
| Warning strong | `chart.5` qua `AppThemeColorRole::StatusWarningStrong` | Trung bình | Không có key strong riêng trong GPUI Kit |
| Destructive surface | `danger.background` | Cao | Status surface |
| Destructive text | `danger.foreground` | Cao | Status foreground |
| Destructive strong | `chart.bearish` qua `AppThemeColorRole::StatusDestructiveStrong` | Trung bình | Không có key strong riêng trong GPUI Kit |
| Muted text | `muted.foreground` qua `AppThemeColorRole::MutedText` | Trung bình | Vai trò text phụ |
| Muted icon | `scrollbar.thumb.hover.background` qua `AppThemeColorRole::MutedIcon` | Trung bình | Không có token muted icon riêng |
| Button hover | `button.hover.background` qua `AppThemeColorRole::ButtonHover` | Trung bình | Role abstraction giữ API theo ngữ nghĩa |
| Button active | `button.active.background` qua `AppThemeColorRole::ButtonActive` | Trung bình | Role abstraction giữ API theo ngữ nghĩa |
| Switch track | `switch.background` qua `AppThemeColorRole::SwitchBackground` | Trung bình | Component-specific key |
| Switch thumb | `switch.thumb.background` qua `AppThemeColorRole::SwitchThumb` | Trung bình | Component-specific key |
| Slider track | `slider.background` qua `AppThemeColorRole::SliderBackground` | Trung bình | Component-specific key |
| Slider thumb | `slider.thumb.background` qua `AppThemeColorRole::SliderThumb` | Trung bình | Component-specific key |
| Description-list surface | `description_list.label.background` qua `AppThemeColorRole::DescriptionListBackground` | Trung bình | Component-specific key |
| Progress surface | `progress.bar.background` qua `AppThemeColorRole::ProgressBackground` | Trung bình | Component-specific key |

## Key GPUI Kit không có biến Figma riêng

Các key cần cho component state hoặc fallback của GPUI Kit được giữ trong `app.json` theo palette đã xác định từ thiết kế: secondary/accent, list/table/tab/sidebar, input, selection, scrollbar, overlay, chart và highlight. Chúng không được sao chép thành constant màu trong Rust.

## Runtime API

```rust
use gpui_kit::component::ThemeMode;
use settings::set_mode;

set_mode(ThemeMode::Dark, cx)?;
```

Màu semantic trong UI dùng enum trực tiếp:

```rust
use constants::design_system::{app_theme_color, AppThemeColorRole};

let color = app_theme_color(cx, AppThemeColorRole::StatusSuccessStrong);
```
