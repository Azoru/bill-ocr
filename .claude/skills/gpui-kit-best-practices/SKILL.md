---
name: gpui-kit-best-practices
description: Dùng khi implement, review, debug hoặc test UI bằng GPUI-Kit, đặc biệt với component selection, Form, Settings, state ownership, layout, overlay, focus, accessibility và testing.
---

# GPUI-Kit Best Practices

Áp dụng skill này cho mọi thay đổi liên quan đến GPUI-Kit trong repository. Tài liệu chi tiết và source of truth về quy tắc là:

- [`docs/gpui-kit-best-practices.md`](../../../docs/gpui-kit-best-practices.md)
- [`docs/gpui-kit-components-reference.md`](../../../docs/gpui-kit-components-reference.md)

Trước khi implement, phải đọc phần liên quan trong hai tài liệu trên và kiểm tra API public trong đúng version `gpui-kit` của workspace. Không suy ra module path, type, trait hoặc builder API chỉ từ tên component trên website hay từ trí nhớ.

## 1. Quy trình bắt buộc

1. Đọc `CLAUDE.md` và xác định phạm vi thay đổi.
2. Đọc view hiện tại, caller, state owner và một implementation tương tự trong repository.
3. Xác định semantic của UI cần xây dựng.
4. Tìm built-in component phù hợp trước khi viết custom markup.
5. Kiểm tra chữ ký API trong source/dependency version đang dùng.
6. Xác định owner của state, controlled value và callback mutation.
7. Xác định setting là immediate hay staged nếu đang làm Form/Settings.
8. Xác định flex axis, sizing contract, flexible boundary và scroll owner.
9. Chọn tầng test thấp nhất đủ chứng minh behavior.
10. Implement thay đổi nhỏ nhất, chạy kiểm chứng mục tiêu và xem lại diff.

Không tạo abstraction, component hoặc dependency mới nếu component/API hiện có đã đáp ứng yêu cầu.

## 2. Component-first rule

Trước khi dùng `div()` cho phần tử tương tác:

1. Phân loại phần tử là semantic control, layout, grouping, label, description hay visual surface.
2. Tra component tương ứng trong `gpui-kit-components-reference.md` và source crate.
3. Dùng component có sẵn nếu nó biểu đạt đúng semantic và behavior.
4. Chỉ dùng `div()` cho layout, grouping, text hoặc surface.
5. Không tự tái tạo focus, keyboard, disabled, selection, dismissal hoặc accessibility bằng pointer handler thủ công.

Mapping mặc định:

| Nhu cầu | Component ưu tiên |
|---|---|
| Command/action | `Button` |
| URL/web/email bên ngoài | `Link` |
| Boolean preference/capability | `Switch` |
| Lựa chọn độc lập | `Checkbox` |
| Nhóm ít lựa chọn loại trừ | `RadioGroup` + `Radio` |
| Danh sách lựa chọn dài | `Select` |
| Selection cần search hoặc multiple | `Combobox` |
| Text một dòng | `Input` |
| Text nhiều dòng | `Textarea` |
| Số có range/step | `NumberInput` |
| Form/confirmation overlay | `Dialog` / `AlertDialog` / `Sheet` |
| Menu command | `DropdownMenu` / `Menu` / `ContextMenu` |
| Giải thích ngắn | `Tooltip` |
| Scroll collection lớn | `VirtualList` / `List` / `DataTable` |

Không dùng `div().on_click(...)` để giả lập `Button`, `Checkbox`, `Switch`, `Select` hoặc menu.

### Custom renderer

`custom renderer` là fallback cuối cùng, không phải lựa chọn ngang hàng với built-in component.

Chỉ dùng custom renderer khi không có component nào biểu đạt đúng semantic, interaction hoặc layout cần thiết. Custom renderer vẫn phải compose từ component GPUI-Kit có sẵn trước khi tạo markup riêng, đồng thời giữ label, focus, keyboard, disabled, validation và accessibility behavior.

## 3. State và ownership

- State phải có một owner rõ ràng và hẹp nhất có thể.
- Domain state nằm ở model/store/feature owner.
- Draft state nằm ở view sở hữu Form.
- Component controlled nhận giá trị hiện tại từ owner và phát callback thay đổi.
- Owner cập nhật state rồi gọi `cx.notify()` sau mutation ảnh hưởng tới UI.
- Không để component state và domain/settings state trở thành hai nguồn sự thật độc lập.
- Dùng `Entity` khi cần state lâu dài, subscription, async task hoặc child entity.
- Dùng `WeakEntity` cho callback quay về owner hoặc task không được giữ view sống lại.
- Lưu `Subscription` và task trên owner phù hợp.
- Không giữ `&mut Window`, `&mut App` hoặc `&mut Context<_>` vượt khỏi lời gọi hiện tại.
- Không tạo entity, task, subscription hoặc mutation nghiệp vụ trong `render`.

ID phải ổn định, duy nhất trong scope và gắn với domain identity. Không dùng random ID mỗi lần render, label có thể dịch hoặc index cho collection có thể sort/filter/insert/delete. Selection phải lưu theo domain ID.

Dùng `Action` cho command cần keyboard shortcut, menu hoặc nhiều nguồn dispatch. Logic command từ toolbar, menu và key binding phải dùng chung.

## 4. Form và Settings

### Form field

Mỗi field nên có:

```text
Label
Description/help text nếu cần
Semantic control
Validation message gần control
```

Dùng `Field`/`Form` làm wrapper và đặt built-in control làm child. Tách validation thành:

1. Input constraint.
2. Domain validation.
3. Form-level validation.

Khi Save thất bại, giữ nguyên draft, hiển thị lỗi gần field và cho phép sửa rồi thử lại. Không submit lặp khi đang lưu.

### Settings hierarchy

Ưu tiên cấu trúc:

```text
Settings
└── SettingPage
    └── SettingGroup
        └── SettingItem
            └── SettingField
                └── Built-in GPUI-Kit control
```

`SettingField` chịu trách nhiệm wrapper cho label, description, validation và placement. Control bên trong được chọn theo semantic:

- `Input`/`InputGroup` cho text.
- `Textarea` cho text nhiều dòng.
- `NumberInput` cho số.
- `Checkbox` cho option độc lập.
- `Switch` cho preference/capability toggle.
- `RadioGroup` cho nhóm lựa chọn nhỏ.
- `Select` cho danh sách dài.
- `Combobox` cho selection cần search/multiple.
- `DatePicker`/`TimeField` cho ngày/giờ.

Custom renderer chỉ được dùng sau khi đã loại trừ các lựa chọn trên và phải ghi rõ lý do.

Phải phân biệt rõ:

- **Immediate setting:** thay đổi committed state và áp dụng behavior ngay; xử lý rollback hoặc báo lỗi nếu persistence thất bại.
- **Staged setting:** cập nhật `SettingsDraft`, không đổi committed snapshot, đánh dấu dirty, validate khi Save, giữ draft khi lỗi và commit khi thành công.

Trong repository này, `SettingsView` sở hữu draft/baseline; `SettingsStore` sở hữu committed snapshot. UI component không thay thế persistence, validation hoặc source of truth này.

Credential/secret phải nằm ngoài settings snapshot, draft, event payload, view state, UI text nhạy cảm và log. UI chỉ hiển thị trạng thái an toàn như `API key configured`; credential flow dùng boundary riêng.

## 5. Layout contract

Trước khi thêm flex modifier, xác định sizing contract của parent và child:

- `h_flex()` có main axis ngang, cross axis dọc.
- `v_flex()` có main axis dọc, cross axis ngang.
- `justify_*` điều khiển main axis.
- `items_*` điều khiển cross axis.
- `gap_*` thuộc parent; padding thuộc container/component phù hợp.
- `h_flex()` mặc định căn giữa theo cross axis; dùng `items_stretch()` khi cần stretch.
- `v_flex()` mặc định stretch theo chiều ngang; dùng `items_start()`/`items_center()`/`items_end()` khi không muốn stretch.

Sizing:

- `flex_1()` dùng cho work area/content/text group cần nhận phần còn lại; nó là grow + shrink với zero basis.
- `flex_grow_1()` chỉ cho phép grow và không tự giải quyết intrinsic minimum.
- `flex_shrink_0()` giữ geometry của sidebar, rail, icon group hoặc action group.
- `flex_none()` tắt grow và shrink cho element cố định.
- `min_w_0()` cho flexible child co theo chiều ngang.
- `min_h_0()` cho flexible child co theo chiều dọc.
- Đặt min reset ở từng flexible boundary trung gian khi cần.
- Không dùng `flex_1()` cho mọi child để lấp khoảng trống.

Built-in control giữ semantic và geometry mặc định. Không áp `flex_1()`, `flex_grow_*()` hoặc `flex_shrink_*()` tùy tiện lên `Button`, `Input`, `Switch`, `Select` hoặc control khác. Chỉ cho control co/giãn khi specification yêu cầu và đã kiểm tra label dài, focus ring, disabled/error state cùng geometry ở cửa sổ hẹp.

Dùng `flex_nowrap()` cho toolbar, Settings row và control row cần ổn định một hàng. Chỉ dùng `flex_wrap()` khi thiết kế cho phép xuống dòng; không dùng wrap để che lỗi sizing hoặc thiếu bounded size.

## 6. Scroll và overlay

- Mỗi vùng scroll chỉ có một owner.
- Scroll owner phải có bounded width/height từ parent.
- Column flexible child thường cần `.flex_1().min_h_0()`.
- Child trung gian có thể cần `.min_w_0()`/`.min_h_0()`.
- Raw scroll pane đo direct child theo scroll axis; `size_full()` hoặc percentage sizing trên scroll axis có thể làm collapse scroll range.
- Dùng `Scrollable`, `VirtualList`, `Table` hoặc abstraction phù hợp thay vì tự dựng behavior bằng nhiều `div`.
- `overflow_hidden()` chỉ clip, không tạo scrolling.
- Không tạo nested scroll ngoài chủ đích.
- Collection lớn phải virtualize.

Overlay phải có focus và dismissal behavior rõ ràng:

- Khi mở overlay, chuyển focus hợp lý.
- Khi đóng, trả focus về trigger hoặc target hợp lệ.
- Modal phải trap focus.
- Overlay lồng nhau đóng từ lớp trên cùng.
- Không request focus vô điều kiện trong `render`.

## 7. Theme và visual design

- Màu application UI lấy từ `cx.theme()`.
- Không hard-code `hex`, `rgb`, `rgba` hoặc `hsla` trong application view.
- Nếu thiếu semantic color, bổ sung ở theme layer.
- Dùng spacing/radius/typography helper theo design system như `p_2()`, `gap_3()`, `w_64()`, `text_sm()` khi phù hợp.
- Padding thuộc component; gap giữa children thuộc parent.
- Tránh cộng hai lần inset hoặc sửa hierarchy bằng offset pixel rời rạc.
- Kiểm tra light, dark, theme khác, resize, zoom và nội dung dài.
- Không coi compile pass là bằng chứng layout hoặc visual đã đúng.

## 8. Async và side effects

- Khởi chạy task từ event handler, lifecycle hook hoặc method có tên, không từ `render`.
- Chạy OCR, parse file và computation nặng trên background executor.
- Mutation Entity phải quay về context phù hợp.
- Giữ task handle nếu task có thể cần cancel.
- Dùng weak entity để task không giữ view đã đóng sống lại.
- Mô hình hóa state rõ ràng: `idle`, `loading`, `loaded`, `failed`, `cancelled` khi cần.
- Hiển thị lỗi phục hồi được trên UI, không chỉ log.
- Gắn request với revision/document/selection identity để loại stale result.
- Chặn submit trùng khi request đang chạy.

## 9. Testing

Chọn tầng thấp nhất đủ chứng minh behavior:

| Behavior | Tầng test |
|---|---|
| Parse, normalize, validation, pure state transition | `#[test]` |
| Entity, action, subscription, async task | `#[gpui_kit::test]` + `TestAppContext` |
| Focus, keyboard, pointer, layout, render | UI integration test render production view |
| Pixel output | Offscreen/pixel test riêng |
| Native window, IME, OS integration | Platform-specific test |

Quy tắc test GPUI-Kit:

- Dùng cùng source/version GPUI-Kit với dependency chính và bật `test-support` trong dev-dependency khi cần.
- Gọi `cx.update(gpui_kit::init)` khi test dùng component library.
- Mở window với `Root` nếu view có overlay, dialog, sheet, notification hoặc tooltip.
- Gọi `window.render_frame(cx)` trước query đầu tiên và sau state, focus, resize hoặc scale factor thay đổi.
- Gắn stable ID; dùng `within()` cho scope lặp.
- Native `div` cần `.test_support()` khi cần query; custom focus element gọi `.test_support()` trước `.track_focus(...)`.
- Interaction phải phát event GPUI thật: `click`, `press`, `input`, `scroll`, `drag_to` và helper phù hợp.
- `input()` gõ vào input đang focus, không tự focus và không tự thay toàn bộ value.
- Với disabled control, thử interaction thật rồi xác nhận state/result không đổi; `disabled() == None` không chứng minh enabled.
- Dùng `wait_for` với timeout hữu hạn; không dùng `sleep` để đồng bộ async test.
- Test failure, cancellation, stale result và duplicate submission khi workflow có async.
- Kiểm tra cả native/accessibility state và kết quả nghiệp vụ.
- Không thêm `aria_label` giả chỉ để query test pass.

## 10. Checklist hoàn tất

Trước khi kết thúc thay đổi GPUI-Kit, xác nhận:

- [ ] Đã đọc tài liệu best practices và component reference liên quan.
- [ ] Đã kiểm tra public API trong đúng version của workspace.
- [ ] State có một owner rõ ràng.
- [ ] Đã chọn đúng `RenderOnce` hoặc `Render`.
- [ ] Không tạo entity/task/subscription hoặc mutation trong `render`.
- [ ] Đã kiểm tra built-in component trước custom markup.
- [ ] Không dùng clickable `div` thay semantic control.
- [ ] ID ổn định theo domain identity.
- [ ] Immediate/staged semantics được xác định.
- [ ] Credential không lọt vào snapshot, event, view state, log hoặc UI text.
- [ ] Main/cross axis, sizing và flexible boundary được xác định.
- [ ] `min_w_0()`/`min_h_0()` đặt đúng boundary.
- [ ] Fixed rail/action group có `flex_shrink_0()` khi cần.
- [ ] Không áp flex modifier tùy tiện lên built-in control.
- [ ] Scroll có bounded size và owner duy nhất.
- [ ] Màu lấy từ `cx.theme()` và không hard-code trong view.
- [ ] Focus, keyboard, disabled, error, loading và overlay behavior được xử lý.
- [ ] Chọn đúng tầng test và đã render frame trước query.
- [ ] Đã chạy format, Clippy và targeted tests theo phạm vi thay đổi.
- [ ] Đã tự xem lại diff và không có thay đổi ngoài phạm vi.

## 11. Anti-patterns

Không chấp nhận các pattern sau nếu không có lý do được ghi rõ:

- Dùng `div()` làm Button, Checkbox, Switch, Select hoặc menu.
- Tạo task, entity hoặc mutation đáng kể trong `render`.
- Dùng random/index-based ID cho item có domain identity.
- Hard-code màu hoặc spacing trong application view.
- Áp `flex_1()`/`flex_grow_*()`/`flex_shrink_*()` tùy tiện lên built-in control.
- Dùng `flex_wrap()` để che lỗi sizing hoặc thiếu bounded size.
- Dùng `overflow_hidden()` như thể nó tạo scrolling.
- Lồng nhiều scroll container không chủ đích.
- Lồng card trong card chỉ để tạo hierarchy.
- Dùng hover làm lối duy nhất tới action quan trọng.
- Dùng tooltip thay label hoặc thông tin bắt buộc.
- Dùng `aria_label` giả để test pass.
- Dùng `sleep` cho async test.
- Đọc snapshot cũ sau interaction mà không render/query lại.
- Giữ API key trong settings, event, view state hoặc log.
- Coi compile pass là bằng chứng UI đúng.
