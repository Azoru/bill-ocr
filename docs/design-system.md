# Design system của ứng dụng

> Design system nằm trong `crates/constants/src/design_system.rs` và `crates/constants/src/layout.rs`.
> API mới dùng prefix `app_`/`APP_`. API cũ vẫn được giữ trong giai đoạn migration.

## 1. Nguyên tắc

Design system dùng hệ lưới cơ sở 4px cho các giá trị hình học:

- spacing và gap;
- chiều cao control;
- padding control;
- kích thước icon và logo;
- radius;
- kích thước layout.

Font size không bị ép thành bội số 4 vì cần cân bằng khả năng đọc và phân cấp typography. Line height ưu tiên nhịp 4px khi phù hợp.

Màu sắc tiếp tục lấy từ theme GPUI (`cx.theme()`), không sao chép thành token màu riêng trong `constants`.

## 2. Import khuyến nghị

Dùng prelude cho UI mới:

```rust
use constants::design_system::app_prelude::*;
```

Hoặc import tường minh để dễ thấy dependency của module:

```rust
use constants::design_system::{
    AppControlSizeExt,
    AppIconSizeExt,
    AppLogoSizeExt,
    AppRadiusExt,
    AppSpacingExt,
    AppTypographyExt,
};
```

Các module token có thể import trực tiếp:

```rust
use constants::design_system::{app_layout, app_spacing, app_typography};
```

## 3. Spacing

Module `app_spacing` cung cấp các token cơ sở:

| Token | Giá trị |
|---|---:|
| `APP_SPACE_0` | 0px |
| `APP_SPACE_1` | 4px |
| `APP_SPACE_2` | 8px |
| `APP_SPACE_3` | 12px |
| `APP_SPACE_4` | 16px |
| `APP_SPACE_5` | 20px |
| `APP_SPACE_6` | 24px |
| `APP_SPACE_8` | 32px |
| `APP_SPACE_10` | 40px |
| `APP_SPACE_12` | 48px |

`AppSpacingExt` cung cấp các method thường dùng:

```rust
use constants::design_system::AppSpacingExt;

let panel = div()
    .app_gap_space_2() // gap: 8px
    .app_pane_padding(); // padding: 16px
```

Khi cần giá trị động hoặc token chưa có method chain tương ứng, dùng `app_spacing::app_space`:

```rust
let gap = app_spacing::app_space(app_spacing::APP_SPACE_6);
let panel = div().gap(gap);
```

## 4. Kích thước control

`AppControlSize` mô tả một control theo bốn thuộc tính: chiều cao, padding ngang, gap nội dung và kích thước icon khuyến nghị.

| Size | Height | Padding ngang | Gap | Icon |
|---|---:|---:|---:|---:|
| `Xs` | 24px | 8px | 4px | 12px |
| `Sm` | 28px | 12px | 4px | 16px |
| `Md` | 32px | 12px | 8px | 16px |
| `Lg` | 36px | 16px | 8px | 20px |

Dùng `AppControlSizeExt` để áp dụng các metric:

```rust
use constants::design_system::{AppControlSizeExt, AppControlSize};

let default_button = div().app_control_md();
let compact_button = div().app_control_size(AppControlSize::Xs);
let icon_box = div().app_control_icon_box(AppControlSize::Sm);
```

`app_control_size` đặt `height`, `padding x` và `gap`; nó không đặt màu, typography hoặc trạng thái tương tác của control.

## 5. Icon và logo

### Icon

`AppIconSizeExt` dùng các box icon sau:

| Method | Kích thước |
|---|---:|
| `app_icon_xs()` | 12px |
| `app_icon_sm()` | 16px |
| `app_icon_md()` | 20px |
| `app_icon_lg()` | 24px |

### Logo

`AppLogoSizeExt` tách riêng kích thước logo khỏi icon:

| Method | Kích thước |
|---|---:|
| `app_logo_sm()` | 24px |
| `app_logo_md()` | 32px |
| `app_logo_lg()` | 40px |

Ví dụ:

```rust
let logo = div()
    .app_logo_md()
    .flex()
    .items_center()
    .justify_center()
    .child(Icon::new(AppLogo::brand()).app_icon_lg());
```

## 6. Radius

`AppRadiusExt` dùng các giá trị trên lưới 4px:

| Method | Radius |
|---|---:|
| `app_radius_xs()` | 4px |
| `app_radius_sm()` | 8px |
| `app_radius_md()` | 12px |
| `app_radius_lg()` | 16px |
| `app_radius_full()` | 9999px |

Ví dụ:

```rust
let card = div().app_radius_md();
let status_pill = div().app_radius_full();
```

## 7. Typography

`AppTypographyExt` áp dụng cả font family, font weight, text size và line height.

| Method | Font | Text | Line height |
|---|---|---:|---:|
| `app_headline_lg()` | Inter, extra bold | 22px | 28px |
| `app_headline_md()` | Inter, extra bold | 16px | 22px |
| `app_title_sm()` | Inter, bold | 14px | 20px |
| `app_body_md()` | Inter, normal | 13px | 20px |
| `app_body_sm()` | Inter, normal | 12px | 16px |
| `app_label_lg()` | Inter, medium | 13px | 18px |
| `app_label_sm()` | Inter, medium | 12px | 14px |
| `app_mono_md()` | JetBrains Mono, normal | 12px | 19px |
| `app_mono_sm()` | JetBrains Mono, medium | 12px | 16px |

Ví dụ:

```rust
let title = Label::new("Q4 Vendor Invoices").app_title_sm();
let value = Label::new("INV-2026-0842").app_mono_md();
```

`AppFontFamily::Ui` là tên khuyến nghị. Biến thể `AppFontFamily::UI` vẫn tồn tại để giữ tương thích với code cũ và cùng ánh xạ tới `Inter`.

## 8. Layout dimensions

Các kích thước layout nằm trong `app_layout`:

| Constant | Giá trị |
|---|---:|
| `APP_DEFAULT_WINDOW_WIDTH` | 1280px |
| `APP_DEFAULT_WINDOW_HEIGHT` | 1024px |
| `APP_TITLE_BAR_HEIGHT` | 40px |
| `APP_PANE_PADDING` | 16px |
| `APP_SIDEBAR_WIDTH` | 240px |
| `APP_SIDEBAR_MIN_WIDTH` | 192px |
| `APP_SIDEBAR_MAX_WIDTH` | 320px |
| `APP_TABS_MIN_WIDTH` | 32px |
| `APP_TABS_MAX_WIDTH` | 300px |

Ví dụ:

```rust
use constants::design_system::app_layout;

let title_bar = div().h(app_layout::APP_TITLE_BAR_HEIGHT);
```

Kích thước cửa sổ mặc định trong code khởi động dùng trực tiếp:

```rust
use constants::design_system::app_layout::{
    APP_DEFAULT_WINDOW_HEIGHT,
    APP_DEFAULT_WINDOW_WIDTH,
};

let bounds = Bounds::centered(
    None,
    size(APP_DEFAULT_WINDOW_WIDTH, APP_DEFAULT_WINDOW_HEIGHT),
    cx,
);
```

## 9. Panel identifiers

`constants::layout::AppPanel` thay cho việc truyền index rời rạc:

```rust
use constants::layout::AppPanel;

let tabs_size = state.read(cx).sizes()[AppPanel::Tabs.index()];
```

Các variant hiện tại là `Tabs`, `Bill` và `Preview`. Các hằng legacy `TABS`, `BILL`, `PREVIEW` vẫn được giữ để code cũ tiếp tục biên dịch.

## 10. Migration từ API cũ

| API cũ | API mới |
|---|---|
| `ComponentSize` | `AppControlSize` |
| `size_md()` | `app_control_md()` |
| `IconSizeExt::icon_lg()` | `AppIconSizeExt::app_icon_lg()` |
| `IconSizeExt::logo_md()` | `AppLogoSizeExt::app_logo_md()` |
| `RadiusExt::app_rounded_sm()` | `AppRadiusExt::app_radius_sm()` |
| `SpacingExt::gap_gutter_sm()` | `AppSpacingExt::app_gap_space_2()` |
| `Typography::title_sm()` | `AppTypographyExt::app_title_sm()` |
| `DEFAULT_WINDOWS_WIDTH` | `app_layout::APP_DEFAULT_WINDOW_WIDTH` |
| `layout::TABS` | `layout::AppPanel::Tabs.index()` |

API cũ chưa bị xoá để tránh breaking change ngoài ý muốn. Code mới nên dùng API có prefix `app_` để tên gọi thể hiện rõ đây là token của ứng dụng, không cạnh tranh với method generic của GPUI hoặc component library.

## 11. Ranh giới của design system

Design system không bao gồm:

- màu theme, vì màu đang do `ActiveTheme`/`cx.theme()` quản lý;
- hành vi button, menu, focus hoặc keyboard, vì các thành phần này thuộc component của GPUI Kit;
- breakpoint, motion hoặc shadow token, vì hiện tại repository chưa có use case ổn định cho các nhóm đó;
- dữ liệu nghiệp vụ, route hoặc trạng thái OCR.

Khi thêm token mới, ưu tiên tên semantic theo vai trò (`APP_SIDEBAR_WIDTH`) thay vì tên hình học chung (`WIDTH_MD`). Điều này giúp call site cho biết kích thước đang áp dụng cho thành phần nào và tránh tạo một namespace helper khó kiểm soát.
