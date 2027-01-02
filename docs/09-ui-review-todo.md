# UI Review TODO

Danh sách task được ghi lại từ lần rà soát UI theo GPUI-Kit. Mỗi task sẽ được thực hiện và kiểm chứng riêng; không đánh dấu hoàn tất chỉ vì code compile được.

## Trạng thái

- `[ ]` Chưa thực hiện
- `[~]` Đang thực hiện
- `[x]` Hoàn tất

## P0 — Behavior và layout nền tảng

### UI-001 — Nối workspace controls với workflow thật

- **Trạng thái:** `[ ]`
- **Mức độ:** P0
- **File liên quan:**
  - `crates/view/src/titlebar_view.rs`
  - `crates/view/src/canvas_view.rs`
  - `crates/view/src/output_view.rs`
- **Vấn đề:** Các control đã render nhưng chưa có behavior hoàn chỉnh:
  - `Drop or Upload`.
  - `Run OCR`.
  - Model dropdown.
  - Bounding-box toggle/count.
  - Zoom in/out, pan, rotate và reset view.
  - Output tabs.
  - Copy và Export.
- **Nguyên nhân:** Chưa có state owner, callback hoặc application action tương ứng; một số menu item còn dùng cùng placeholder action.
- **Hệ quả:** Người dùng có thể click control nhưng UI hoặc workflow không phản hồi.
- **Hướng xử lý:** Nối control vào command/action và application state đúng owner. Toolbar, menu và keyboard shortcut phải dùng chung command nếu có.
- **Tiêu chí hoàn tất:**
  - Mỗi control có behavior hoặc trạng thái disabled được giải thích rõ.
  - State được sở hữu ở feature/application owner phù hợp.
  - Không còn placeholder action không có consumer.
  - Có test cho action chính.

### UI-002 — Tách `ResizableState` theo panel topology

- **Trạng thái:** `[ ]`
- **Mức độ:** P0
- **File liên quan:** `crates/view/src/app_view.rs:17,30,47-86,151-180`
- **Vấn đề:** Một `ResizableState` được dùng chung cho Workspace 3 panel và History/Settings 2 panel. Subscription cũng luôn đọc `sizes().first()` như sidebar width.
- **Nguyên nhân:** State layout được sở hữu ở `AppView` nhưng topology thay đổi theo `AppScreen`; `ResizableState` lưu kích thước theo index và đồng bộ số panel.
- **Hệ quả:** Kích thước panel có thể bị diễn giải lại hoặc mất khi chuyển màn hình; sidebar width có thể đọc nhầm state của topology khác.
- **Hướng xử lý:** Tách state theo topology hoặc tạo layout state keyed theo `AppScreen`. Tách logic sidebar width khỏi state panel không tương ứng.
- **Tiêu chí hoàn tất:**
  - Workspace giữ được kích thước canvas/output khi quay lại.
  - History/Settings không làm thay đổi layout state của Workspace.
  - Sidebar width được quản lý nhất quán.
  - Có test hoặc UI verification cho resize rồi chuyển screen rồi quay lại.

### UI-003 — Bổ sung bounded flexible content dưới title bar

- **Trạng thái:** `[ ]`
- **Mức độ:** P0
- **File liên quan:** `crates/view/src/app_view.rs:185-193`
- **Vấn đề:** Root có title bar cố định và content nhưng content chưa thể hiện rõ flexible height boundary bằng `.flex_1().min_h_0()`.
- **Nguyên nhân:** Chưa hoàn thiện contract giữa `v_flex()` root, `TitleBarView` và `h_resizable` content.
- **Hệ quả cần kiểm chứng:** Ở cửa sổ thấp hoặc scale factor lớn, content có thể overflow/collapse vì title bar và content cùng cạnh tranh chiều cao.
- **Hướng xử lý:** Đặt content vào boundary flexible bounded dưới title bar; rà soát các boundary trung gian.
- **Tiêu chí hoàn tất:**
  - Title bar giữ chiều cao cố định.
  - Main content nhận phần chiều cao còn lại.
  - Content có `.flex_1().min_h_0()` ở boundary phù hợp.
  - Không tạo nested scroll ngoài chủ đích.
  - Đã kiểm tra cửa sổ thấp và scale factor khác nhau.

### UI-004 — Thêm scroll hoặc virtualization cho History

- **Trạng thái:** `[ ]`
- **Mức độ:** P0
- **File liên quan:** `crates/view/src/history_view.rs:186-247`
- **Vấn đề:** `history_table` có `.flex_1().min_h_0()` nhưng không có scroll owner, `VirtualList`, `List` hoặc `DataTable`.
- **Nguyên nhân:** Flexible height bị nhầm là đã cung cấp scrolling.
- **Hệ quả:** Row vượt quá viewport không thể truy cập; collection dài bị materialize/render cùng lúc.
- **Hướng xử lý:** Chọn một scroll owner có bounded height; dùng component virtualization nếu history có thể dài.
- **Tiêu chí hoàn tất:**
  - Mỗi vùng History chỉ có một scroll owner.
  - Collection dài được virtualize khi cần.
  - Row identity và selection dùng domain ID.
  - Có test scroll tới row cuối hoặc test collection dài.
  - Có empty state cho collection rỗng.

### UI-005 — Thêm scroll cho output text/OCR result

- **Trạng thái:** `[ ]`
- **Mức độ:** P0
- **File liên quan:** `crates/view/src/output_view.rs:97-138`
- **Vấn đề:** Output body là vùng flexible nhưng text content dùng `.h_full()` và không có `TextView`, `Scrollable` hoặc scrollbar.
- **Nguyên nhân:** `h_full()` không tạo scroll range; chưa có scroll owner cho OCR result dài.
- **Hệ quả:** Kết quả dài hơn viewport có thể bị cắt hoặc overflow, người dùng không đọc được toàn bộ kết quả.
- **Hướng xử lý:** Dùng content-sized child trong bounded scroll owner hoặc component scroll phù hợp.
- **Tiêu chí hoàn tất:**
  - Output body có bounded height.
  - Nội dung dài cuộn được.
  - Chỉ có một scroll owner.
  - Không dùng `overflow_hidden()` thay cho scrolling.
  - Có test output ngắn, output dài và resize.

### UI-006 — Nhất quán hóa semantics của theme

- **Trạng thái:** `[ ]`
- **Mức độ:** P0
- **File liên quan:**
  - `crates/view/src/settings_view.rs:35-69`
  - `crates/settings/src/theme.rs:108-135`
- **Vấn đề:** Chọn theme áp dụng theme global ngay, nhưng `SettingsStore` chỉ nhận giá trị khi Save.
- **Nguyên nhân:** Theme đang đồng thời mang semantics immediate ở runtime và staged trong `SettingsDraft`.
- **Hệ quả:** Runtime theme, draft và committed snapshot có thể khác nhau. Save lỗi hoặc rời Settings không Save có thể để lại theme runtime không khớp committed state.
- **Hướng xử lý:** Chọn rõ một policy: theme immediate và commit/persist ngay, hoặc theme staged và chỉ áp dụng sau Save. Đồng bộ `Reset` và Save error theo policy đó.
- **Tiêu chí hoàn tất:**
  - Policy immediate/staged được ghi rõ trong code và tài liệu liên quan.
  - Runtime state và committed snapshot không lệch ngầm định.
  - Reset và Save error hoạt động đúng.
  - Có test chọn theme, reset, save thành công và save thất bại.

## P1 — Semantic component

### UI-007 — Thay Button giả lập selection bằng semantic selection control

- **Trạng thái:** `[ ]`
- **Mức độ:** P1
- **File liên quan:**
  - `crates/view/src/settings_view.rs:541-592`
  - `crates/view/src/settings_view.rs:706-765`
  - `crates/view/src/output_view.rs:57-95`
- **Vấn đề:** Language, Default output tab, JSON formatting và Output tabs đang dùng Button rồi đổi variant để biểu diễn selected state.
- **Nguyên nhân:** Visual state được implement trước semantic component.
- **Hệ quả:** Thiếu radio/tab semantics, selected state trong accessibility tree và keyboard navigation phù hợp.
- **Hướng xử lý:** Dùng `RadioGroup` cho nhóm option nhỏ; dùng component Tabs/API phù hợp cho output tabs; giữ state ở owner theo controlled pattern.
- **Tiêu chí hoàn tất:**
  - Control công bố đúng role và selected state.
  - Keyboard navigation hoạt động.
  - Visual state vẫn khớp thiết kế.
  - Có test interaction và accessibility state.

### UI-008 — Dùng `NumberInput` cho numeric settings

- **Trạng thái:** `[ ]`
- **Mức độ:** P1
- **File liên quan:** `crates/view/src/settings_view.rs:626-704`
- **Vấn đề:** DPI và confidence threshold đang dùng Button cộng/trừ với `div` hiển thị value.
- **Nguyên nhân:** Custom stepper được dùng dù component reference xác định `NumberInput` là control ưu tiên cho số có range/step.
- **Hệ quả:** Thiếu input trực tiếp, numeric semantics, keyboard behavior, accessible label, validation message gần field và disabled state ở min/max.
- **Hướng xử lý:** Dùng `NumberInput` nếu API đáp ứng behavior; nếu không, ghi rõ lý do và bổ sung semantics/keyboard/validation còn thiếu.
- **Tiêu chí hoàn tất:**
  - Range và step được biểu diễn rõ.
  - Giá trị invalid hiển thị lỗi gần field.
  - Keyboard increment/decrement hoạt động.
  - Không tạo stepper custom nếu built-in component đáp ứng đủ.

### UI-009 — Dùng domain ID cho History row

- **Trạng thái:** `[ ]`
- **Mức độ:** P1
- **File liên quan:**
  - `crates/view/src/history_view.rs:186-209`
  - `crates/view/src/history_view.rs:265-318`
- **Vấn đề:** Row ID dùng `name` hiển thị: `.id(format!("history-row-{name}"))`.
- **Nguyên nhân:** `history_row` chưa nhận `HistoryId` hoặc `DocumentId`.
- **Hệ quả:** Tên file trùng hoặc thay đổi có thể gây duplicate ID, sai focus/query hoặc state reconciliation không ổn định.
- **Hướng xử lý:** Truyền domain identity cùng row data; tách ID nghiệp vụ khỏi text hiển thị.
- **Tiêu chí hoàn tất:**
  - Row dùng `HistoryId` hoặc `DocumentId` ổn định.
  - Selection dùng domain ID.
  - Test duplicate filename và reorder/filter.

## P2 — UX và trạng thái biên

### UI-010 — Thêm empty state cho search/filter không có kết quả

- **Trạng thái:** `[ ]`
- **Mức độ:** P2
- **File liên quan:** `crates/view/src/history_view.rs:193-246`
- **Vấn đề:** Empty placeholder chỉ render khi `entries.is_empty()`. Query/filter không match tạo vùng trống không có thông báo.
- **Hướng xử lý:** Phân biệt empty store với empty result sau search/filter; có thể thêm action xóa query/filter.
- **Tiêu chí hoàn tất:** Hiển thị rõ ít nhất `No processed documents` và `No documents match the current search/filter` trong đúng tình huống.

### UI-011 — Bổ sung bounded scroll/overflow strategy cho Canvas preview

- **Trạng thái:** `[ ]`
- **Mức độ:** P2
- **File liên quan:**
  - `crates/view/src/canvas_view.rs:63-75`
  - `crates/view/src/canvas_view.rs:80-190`
  - `crates/view/src/canvas_view.rs:205-240`
- **Vấn đề:** Preview có kích thước cố định `490 × 656` nhưng viewport chưa có scroll owner hoặc strategy rõ ràng cho cửa sổ thấp. `canvas_toolbar` là element absolute, width cố định nhưng vẫn dùng `.flex_1()`.
- **Hướng xử lý:** Chọn rõ scale-to-fit hoặc scroll cho preview; giữ toolbar fixed geometry; bỏ flex modifier không cần thiết khỏi element fixed-size.
- **Tiêu chí hoàn tất:** Preview không mất nội dung ở cửa sổ thấp; zoom/resize/focus ring được kiểm tra; toolbar giữ geometry ổn định.

### UI-012 — Bổ sung UI integration tests cho production views

- **Trạng thái:** `[ ]`
- **Mức độ:** P2
- **Phạm vi:** Settings, History, Workspace shell, Output, resize, focus/keyboard và scroll.
- **Vấn đề:** Test hiện có chủ yếu là pure logic; chưa có GPUI/UI test cho production views và layout behavior.
- **Hướng xử lý:** Dùng tầng test thấp nhất đủ chứng minh behavior: `#[test]` cho pure logic, `#[gpui_kit::test]` cho entity/action/async, UI integration cho render/focus/keyboard/layout.
- **Tiêu chí hoàn tất:**
  - Settings save/reset, validation, theme và disabled Save được test.
  - History search/filter/empty/scroll được test.
  - Resize và chuyển screen được test hoặc verified bằng headless UI.
  - Output tab/action và Canvas controls được test khi đã nối behavior.
  - Render frame trước query và sau mutation.
  - Disabled state được kiểm tra bằng interaction thật.

## P3 — Token và visual verification

### UI-013 — Rà soát hard-coded geometry theo design token

- **Trạng thái:** `[ ]`
- **Mức độ:** P3
- **Phạm vi:**
  - `crates/view/src/canvas_view.rs`
  - `crates/view/src/history_view.rs`
  - `crates/view/src/navigation_view.rs`
  - `crates/view/src/output_view.rs`
  - `crates/view/src/settings_view.rs`
  - `crates/view/src/titlebar_view.rs`
- **Vấn đề:** Nhiều kích thước dùng raw `px(...)` cho header, padding, column width, preview và toolbar. Không phải raw pixel nào cũng sai, nhưng cần phân biệt token/layout spacing với geometry vật lý.
- **Hướng xử lý:** Dùng constant/helper khi đã có token tương ứng; giữ raw pixel khi cần geometry vật lý hoặc design cố định và ghi rõ lý do.
- **Tiêu chí hoàn tất:** Không còn raw geometry không có lý do; visual không thay đổi ngoài phạm vi.

### UI-014 — Kiểm chứng visual theo theme và kích thước cửa sổ

- **Trạng thái:** `[ ]`
- **Mức độ:** P3
- **Phạm vi:** Workspace, History, Settings ở light và dark theme.
- **Vấn đề:** Compile và Clippy không chứng minh layout, focus hoặc visual đúng.
- **Hướng xử lý:** Kiểm tra cửa sổ mặc định, hẹp/thấp, scale factor khác nhau, text dài, OCR result dài, focus ring, disabled, error và loading.
- **Tiêu chí hoàn tất:** Báo cáo rõ phần đã kiểm tra bằng mắt, phần đã kiểm tra bằng UI test và mismatch còn lại nếu có.

## Thứ tự thực hiện đề xuất

1. UI-002 — Tách `ResizableState`.
2. UI-003 — Sửa bounded root content.
3. UI-004 — History scroll/virtualization.
4. UI-005 — Output scroll.
5. UI-006 — Chốt theme semantics.
6. UI-007 — Semantic selection controls.
7. UI-008 — `NumberInput`.
8. UI-009 — Stable domain ID.
9. UI-010 — Filter empty state.
10. UI-011 — Canvas viewport strategy.
11. UI-001 — Nối workflow controls.
12. UI-012 — UI integration tests.
13. UI-013 — Rà token và geometry.
14. UI-014 — Visual verification.

## Quan hệ phụ thuộc

```text
UI-002 ─┐
UI-003 ─┼─> UI-004 / UI-005 / UI-011
UI-006 ─┘

UI-007 ─┐
UI-008 ─┼─> UI-012
UI-009 ─┘

UI-001 ───────────────> UI-012
UI-010 ───────────────> UI-012
UI-013 / UI-014 ──────> sau các task layout chính
```

## Trạng thái kiểm chứng nền

- `cargo check --workspace --all-targets --locked`: **PASS**.
- `cargo clippy --workspace --all-targets --locked -- -D warnings`: **PASS**, có warning sẵn về workspace dependency `gpui_tokio` chưa được dùng.
- `cargo test --workspace --locked`: **FAIL** vì test logging ngoài phạm vi UI:
  - `logging::tests::project_filter_handles_native_and_bridged_events_before_writing`
  - Assertion: `text.contains("bridged project event")`
- Review này không sửa source Rust và không đánh dấu task nào hoàn tất.
