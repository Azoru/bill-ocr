# Settings

Settings là màn hình độc lập với OCR, phù hợp triển khai sớm sau app shell.

## Mục tiêu

Cho phép người dùng cấu hình appearance, hành vi lưu kết quả, notification và ngôn ngữ giao diện.

## State

```text
SettingsView
├── draft: SettingsDraft
├── baseline: SettingsSnapshot
├── dirty: bool
└── save_state: SaveState

SettingsStore (application-scoped)
└── committed: SettingsSnapshot
```

```text
SettingsDraft
├── theme_preference: Light | Dark | System
├── auto_save: bool
├── notifications: bool
└── language: Language
```

`SettingsView` chỉ sở hữu `draft` và `baseline` để phục vụ chỉnh sửa. `SettingsStore` là source of truth của `committed` snapshot sau Save thành công. `dirty` có thể suy ra bằng so sánh draft với baseline hoặc lưu rõ ràng nếu cần. Workspace và service không đọc state từ `SettingsView`.

## Appearance

### Light và Dark

- Người dùng chọn mode cố định.
- Mode cố định không bị thay đổi khi OS appearance đổi.

### System

- Đọc `Window::appearance()` tại thời điểm chọn và khi window khởi tạo.
- Map `Light`/`VibrantLight` thành Light.
- Map `Dark`/`VibrantDark` thành Dark.
- Theo dõi thay đổi appearance bằng API observer của GPUI.
- Không tạo implementation layout riêng cho từng theme.

## Auto-save

Khi bật:

- Tự lưu kết quả OCR sau khi job hoàn tất.
- Tự lưu chỉnh sửa nếu persistence hỗ trợ draft.

Khi tắt:

- Giữ kết quả trong memory hoặc trạng thái chưa lưu.
- Cảnh báo khi người dùng rời màn hình nếu có thay đổi chưa lưu.

## Notifications

Tối thiểu cần phân biệt:

- OCR hoàn tất.
- OCR thất bại.
- File không hợp lệ.
- Kết quả cần review.

Notification không được chứa raw text hoặc dữ liệu tài chính nhạy cảm.

## Language

Language là enum, bắt đầu với:

```text
English | Vietnamese
```

Không ghép câu từ nhiều mảnh khi có i18n. Key dịch nên mô tả ý nghĩa, không dùng text hiển thị làm key.

## Reset và Save Changes

### Reset

- Đưa draft về snapshot mặc định hoặc saved snapshot, cần chốt rõ behavior sản phẩm.
- Nếu có thay đổi chưa lưu, cần cập nhật dirty state.
- Không xóa dữ liệu OCR hoặc history.

### Save Changes

```text
Idle → Saving → Saved
             └→ Failed(error)
```

- Chỉ cập nhật saved snapshot sau khi persistence thành công.
- Khi thất bại phải giữ draft và hiển thị lỗi có thể phục hồi.
- Không dùng `unwrap`, `expect` hoặc panic cho lỗi ghi settings.

## Persistence

Settings store cần lưu:

- theme preference, không chỉ active resolved mode;
- auto-save;
- notifications;
- language.

Resolved Light/Dark được tính lại từ preference và window appearance khi khởi động.

## Test

- Light/Dark bỏ qua window appearance.
- System theo đúng bốn biến thể appearance.
- Switch cập nhật draft, không tự báo saved nếu chưa Save.
- Reset khôi phục đúng snapshot đã chọn.
- Save success cập nhật saved snapshot.
- Save failure giữ draft và hiển thị lỗi.
- Rời màn hình khi dirty có cảnh báo phù hợp.