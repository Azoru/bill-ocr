# App shell và navigation

Đây là tầng UI đơn giản nhất, làm nền cho các màn hình nghiệp vụ.

## Phạm vi

- Một window chính.
- Title bar.
- Sidebar điều hướng.
- Khu vực content của screen hiện tại.
- Theme runtime.
- Resize/collapse sidebar.

## Màn hình

Navigation gồm ba screen:

```text
Workspace | History | Settings
```

`AppView` là owner của `active_screen`, `ShellState`, `ApplicationRuntime` và lifecycle của các entity con. Navigation chỉ gửi `AppScreen`; không tự sửa state màn hình đích. `ApplicationRuntime` giữ các store/coordinator application-scoped; screen entity nhận capability handle từ AppView thay vì tìm ngược qua AppView.

## State đề xuất

```text
NavigationState
├── active_screen: AppScreen
└── pending_navigation: Option<AppScreen>

SidebarState
├── collapsed: bool
├── width
└── last_expanded_width
```

`active_screen` là enum, không dùng string label. Chiều rộng sidebar lưu theo layout state nếu sản phẩm cần giữ giữa các lần mở app.

## Hành vi

- Click item chuyển screen và cập nhật active state.
- Sidebar có thể collapse/expand.
- Resize dưới ngưỡng sẽ chuyển sang collapsed mode.
- Khi collapsed, mỗi item vẫn có active state và tooltip.
- Title bar hiển thị tên screen hiện tại.
- Toolbar chỉ hiện công cụ liên quan đến Workspace.
- Mỗi window chỉ có một root UI.

## Theme

- Khởi tạo `gpui_kit::init(cx)` trước khi tạo component.
- Dùng semantic token từ `cx.theme()`.
- `System` map `WindowAppearance` sang `ThemeMode`.
- Observer appearance chỉ áp dụng lại theme khi preference là `System`.
- Không hardcode màu trong Rust; mapping nằm ở `docs/theme-mapping.md` và theme JSON.

## Trạng thái cần có

- Screen đang hoạt động.
- Sidebar expanded/collapsed.
- Width hợp lệ và width dưới ngưỡng.
- Window vừa khởi tạo.
- Theme Light/Dark/System.

## Test

- Navigation chuyển đúng cả ba `AppScreen`.
- Active state chỉ có một item.
- Collapse/expand không làm mất screen hiện tại.
- Resize dưới ngưỡng chuyển collapsed.
- System theme map đúng với Light, VibrantLight, Dark và VibrantDark.
- Title bar không hiển thị Workspace tools ở History/Settings.