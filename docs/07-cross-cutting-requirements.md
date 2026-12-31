# Yêu cầu dùng chung

Các yêu cầu này áp dụng cho toàn bộ ứng dụng, không thuộc riêng một màn hình.

## Error handling

- Lỗi phục hồi được phải hiện trên UI.
- Lỗi cần phân biệt invalid input, permission, file, OCR, persistence và system error.
- Error hiển thị cho người dùng không chứa stack trace hoặc dữ liệu chứng từ nhạy cảm.
- Retry/cancel chỉ hiện khi thao tác đó thực sự hỗ trợ.
- Không dùng `unwrap()`, `expect()` hoặc `panic!` cho lỗi runtime có thể xảy ra.

## Security và privacy

Chứng từ có thể chứa thông tin cá nhân, tài chính và mã số thuế.

- Không đưa chứng từ thật vào repo, log hoặc fixture khi chưa ẩn danh.
- Không gửi file hoặc raw text ra dịch vụ ngoài khi chưa được phép.
- Log chỉ ghi metadata tối thiểu và phải mask giá trị nhận diện.
- Kiểm tra path traversal và quyền đọc/ghi.
- File tạm và cache có policy xóa rõ ràng.
- Không dùng tên file hoặc nội dung người dùng làm HTML/command không kiểm soát.
- Khi xóa dữ liệu phải xác định rõ xóa history, result, cache hay file nguồn.

## Async và lifecycle

- OCR, parse file và persistence chạy trên background executor.
- `render` chỉ mô tả UI; không tạo task, entity, subscription hoặc side effect nghiệp vụ trong render.
- Task giữ bởi owner và dùng weak entity khi cập nhật UI.
- Kết quả async phải kiểm tra entity còn sống và revision còn hợp lệ.
- Giữ dữ liệu cũ khi refresh nếu behavior cho phép.
- Trạng thái cần biểu diễn idle/loading/loaded/failed/cancelled.

## Accessibility và keyboard

- Mọi control tương tác được bằng keyboard.
- Focus ring phải nhìn thấy.
- Label/role/value phù hợp với control.
- Không dựa chỉ vào màu để biểu diễn status.
- Tooltip cho icon button không có text.
- Hỗ trợ DPI/font scale.
- Keyboard shortcut dùng chung command với menu/toolbar khi có.
- Overlay chuyển focus vào vùng hợp lệ và trả focus khi đóng.

## Layout và hiệu năng

- Dùng component GPUI Kit có sẵn khi phù hợp.
- Dùng stable ID theo domain.
- Danh sách dài phải virtualize.
- Tránh scroll lồng nhau không cần thiết.
- Dùng `min_w_0()`/`min_h_0()` cho child cần co lại trong flex.
- Không đo geometry nếu layout tự nhiên đã đủ.
- Không tạo entity lặp lại trong render.

## Theme

- Màu lấy từ `cx.theme()` qua `ActiveTheme`.
- Radius và layout ưu tiên token/helper của design system.
- Không hardcode `rgb`, `hsla` hoặc hex trong Rust.
- Nếu thiếu semantic key, cập nhật theme mapping/JSON sau khi xác định vai trò, không chọn màu gần đúng tùy ý.
- Light và Dark dùng cùng implementation layout.

Xem thêm [theme mapping](theme-mapping.md).

## Testing strategy

### Unit test

Dùng cho:

- Validation.
- Mapping enum.
- Revision/stale result.
- Chuẩn hóa dữ liệu.
- Tính tổng và rule nghiệp vụ.

### GPUI entity test

Dùng cho:

- Entity state.
- Action/callback.
- Subscription.
- Async state transition.

### Headless window test

Dùng khi cần chứng minh:

- Focus.
- Keyboard/mouse interaction.
- Layout.
- Component rendering/query.

Sau mỗi mutation từ bên ngoài cần render lại frame trước khi query snapshot.

### Integration/platform test

Dùng riêng cho:

- Native file dialog.
- OS appearance thật.
- Clipboard.
- Window/platform behavior.
- Pixel/visual comparison.

Không gọi OCR engine thật hoặc network thật trong unit test; dùng fixture output đã kiểm soát và đã ẩn danh.

## Definition of done cho mỗi feature

- Domain type và owner được xác định.
- Trạng thái chính, empty, loading, failed và cancelled được xét đến.
- Error có đường hiển thị hoặc phục hồi.
- ID ổn định.
- Theme token đúng.
- Test ở tầng thấp nhất đủ chứng minh behavior.
- Không có dữ liệu nhạy cảm trong log/fixture.
- `cargo fmt`, `cargo clippy -- -D warnings` và test liên quan pass.
- Đã tự xem diff, không có file tạm hoặc thay đổi ngoài phạm vi.