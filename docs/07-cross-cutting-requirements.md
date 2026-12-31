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

## State, ownership và dependency

- Mỗi state có đúng một owner ghi state đó; không tạo một `Global<AppState>` chứa toàn bộ ứng dụng.
- `Global<ThemeSettings>` chỉ giữ theme preference, embedded theme config và active resolved mode.
- State application-scoped sống qua navigation thuộc `ApplicationRuntime`, gồm các store/coordinator độc lập như `DocumentStore`, `OcrJobStore`, `OcrCoordinator`, `OcrResultStore`, `HistoryStore`, `SettingsStore`, `NotificationCenter` và `ExportCoordinator`.
- State screen-local thuộc đúng Entity màn hình: selection, query/filter/sort, viewport, editor draft và settings draft không được đưa vào application scope nếu không có use case rõ ràng.
- `AppView` là composition root: tạo Entity, giữ lifecycle và inject capability handle tối thiểu vào view. View không tìm ngược `AppView` để lấy service và không đọc trực tiếp Entity của màn hình khác.
- Cross-screen communication dùng domain ID, semantic command hoặc application-scoped store; không truyền toàn bộ Entity hoặc canonical result giữa các screen.
- `SettingsView` chỉ sở hữu draft; `SettingsStore` sở hữu committed snapshot. Workspace và coordinator không đọc state từ `SettingsView`.
- `OcrCoordinator` sở hữu task, cancellation và revision policy của OCR để job tiếp tục đúng khi người dùng chuyển màn hình.
- Store/coordinator không giữ strong reference ngược tới view. Capability callback và async update dùng `WeakEntity` khi phù hợp.

## Async và lifecycle

- OCR, parse file và persistence chạy trên background executor.
- `render` chỉ mô tả UI; không tạo task, entity, subscription hoặc side effect nghiệp vụ trong render.
- Task giữ bởi owner và dùng weak entity khi cập nhật UI.
- Kết quả async phải kiểm tra entity còn sống và revision còn hợp lệ.
- Giữ dữ liệu cũ khi refresh nếu behavior cho phép.
- Trạng thái cần biểu diễn idle/loading/loaded/failed/cancelled.
- Task của workflow application-scoped thuộc service/coordinator; task chỉ phục vụ presentation cục bộ mới thuộc view.
- Subscription được giữ trong owner tương ứng, không `detach()` mặc định; subscription của view chỉ dùng để cập nhật presentation từ state owner.

## ApplicationEventHub và event flow

- `ApplicationEventHub` là boundary cho typed application/domain event, nằm trong `ApplicationRuntime` do `AppView` sở hữu; `ApplicationRuntime` là owned struct, không phải một service locator hoặc source of truth.
- View phát command qua capability hẹp. Service/coordinator xử lý nghiệp vụ và publish event định danh tối thiểu vào hub.
- Store/workflow là consumer chính của domain event để cập nhật projection, persistence hoặc notification. View subscribe vào store/state owner cần render, không tự lặp lại nghiệp vụ của consumer khác.
- Event không thay command và không mang raw document, raw OCR result, credential, API key hoặc dữ liệu tài chính không cần thiết. Consumer đọc state mới từ store bằng ID.
- Event có `event_id`, aggregate ID phù hợp và revision khi workflow có thể trả kết quả cũ. Consumer phải idempotent theo event identity/revision.
- EventHub không replay event. Startup recovery phải đọc persistence; không dựa vào event cũ trong memory.
- Với OCR, `OcrCoordinator` giao result cho `OcrResultStore` để revision-check trước, rồi phát job lifecycle event khi result được chấp nhận; `OcrJobStore`, `HistoryStore`, auto-save workflow và `NotificationCenter` cập nhật state/projection. `WorkspaceView` và `HistoryView` chỉ subscribe vào các store cần thiết.
- Các sequence và publisher/consumer mapping chi tiết nằm trong [domain model và state](00-domain-model-and-state.md#6-applicationeventhub-và-event-contract).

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