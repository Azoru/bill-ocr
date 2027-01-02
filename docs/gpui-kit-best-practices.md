# GPUI-Kit Best Practices

> Tài liệu baseline tạm thời cho việc phát triển UI, component, state và test bằng GPUI-Kit trong repository này.
>
> Nội dung được tổng hợp từ:
>
> - [Coding Guides](https://gpui-kit.com/docs/coding-guides/)
> - [Design Guides](https://gpui-kit.com/docs/design-guides/)
> - [Testing](https://gpui-kit.com/docs/test/)
>
> Đây chưa phải tài liệu skill hoàn chỉnh. Khi có thêm thông tin từ project hoặc guides, cần cập nhật tài liệu này thay vì tạo các quy tắc rời rạc.

## 1. Phạm vi và nguyên tắc ưu tiên

Khi implement hoặc review code GPUI-Kit, áp dụng thứ tự ưu tiên sau:

1. Đúng semantic và behavior của component.
2. State có owner rõ ràng, không có nhiều nguồn sự thật.
3. Keyboard, focus và accessibility hoạt động đúng.
4. Layout co giãn đúng khi resize và zoom.
5. Theme/token nhất quán giữa light, dark và theme khác.
6. Visual hierarchy, spacing và typography nhất quán.
7. Test chứng minh được behavior ở tầng thấp nhất đủ dùng.

`CLAUDE.md` là nguồn quy định cấp repository. Tài liệu này bổ sung cách áp dụng các guides vào project, không thay thế các quy tắc trong `CLAUDE.md`.

---

## 2. Kiến trúc và dependency direction

### 2.1. Hướng phụ thuộc

Giữ dependency đi theo hướng:

```text
app shell → feature crate → application component → GPUI-Kit → GPUI base
```

- App shell chủ yếu ghép cửa sổ, global state và feature.
- Feature lớn nên chứa model, service, view, command, dialog và workflow liên quan trong cùng feature boundary.
- Component dùng lại không được phụ thuộc ngược vào một màn hình cụ thể.
- Không tạo crate `shared` kiểu thùng chứa mọi thứ.
- Không gom toàn bộ model, view hoặc command của mọi feature vào một thư mục global nếu điều đó làm mất feature boundary.
- Tránh dependency cycle.

Trong repository này, application shell nằm ở `crates/app`, còn feature/UI hiện nằm chủ yếu ở `crates/view`, `crates/settings`, `crates/models` và các crate hỗ trợ.

### 2.2. Khởi tạo GPUI-Kit

Gọi `gpui_kit::init(cx)` một lần trước khi tạo component-backed views. Mỗi window chỉ có một `Root` ở lớp ngoài cùng; không tạo `Root` riêng cho từng screen hoặc overlay.

```rust
app.run(move |cx| {
    gpui_kit::init(cx);

    gpui_kit::open_window(WindowOptions::default(), cx, |window, cx| {
        cx.new(|cx| AppView::new(window, cx))
    })
    .detach_and_log_err(cx);
});
```

Không gọi `init` lặp lại trong `render`, constructor của từng component hoặc mỗi lần đổi screen.

---

## 3. Chọn loại component và ownership

### 3.1. `RenderOnce` và `Render`

Dùng `RenderOnce` cho component nhẹ:

- Nhận props/callback hiện tại.
- Không cần lifecycle riêng.
- Không giữ subscription hoặc async task lâu dài.
- Có thể render lại hoàn toàn từ props.

Dùng `Render` và `Entity<T>` khi view cần:

- State lâu dài.
- Subscription hoặc observer.
- Async task.
- Child entity.
- Cập nhật tăng dần.
- Lifecycle gắn với một owner cụ thể.

Không biến mọi phần tử giao diện thành `Entity`. Chọn entity boundary theo behavior và lifecycle, không theo độ dài của builder chain.

### 3.2. State owner

State phải nằm ở owner hẹp nhất có thể:

- Domain state nằm trong model/store/feature owner.
- Draft state nằm trong View sở hữu form.
- State tạm của một component nằm trong component hoặc keyed state phù hợp.
- State toàn ứng dụng chỉ dùng Global khi thực sự application-scoped.
- Child entity được parent sở hữu mạnh; reference quay lại parent dùng `WeakEntity`.

Không giữ các borrow sau khi kết thúc lời gọi hiện tại:

- `&mut Window`
- `&mut App`
- `&mut Context<_>`

Thay vào đó, lưu handle như `Entity`, `WeakEntity`, `FocusHandle`, scroll handle, task handle hoặc domain ID.

### 3.3. Subscription và task ownership

- Lưu `Subscription` trên View/Entity sở hữu callback.
- Lưu task lặp trên owner để owner bị drop có thể hủy task.
- Không dùng `detach()` mặc định cho subscription hoặc task lặp.
- Dùng weak entity nếu task không được phép giữ View sống lại.
- Xử lý việc entity/window đã bị đóng như một lifecycle case bình thường.

Ví dụ dạng ownership:

```rust
pub struct DocumentView {
    document: Entity<DocumentState>,
    _subscriptions: Vec<Subscription>,
    ocr_task: Option<Task<()>>,
}
```

---

## 4. Component-first rule

Đây là quy tắc bắt buộc khi xây dựng Form, Settings và mọi UI tương tác.

Trước khi viết một phần tử bằng `div()`:

1. Xác định phần tử đó là layout, visual surface hay semantic control.
2. Tìm component GPUI-Kit tương ứng.
3. Dùng component có sẵn nếu nó biểu đạt đúng behavior.
4. Chỉ dùng `div()` cho layout, grouping, label, description hoặc surface.
5. Không tự tái tạo focus, keyboard, disabled, selection, dismissal hoặc accessibility behavior bằng pointer handler thủ công.

### 4.1. Mapping semantic component

| Nhu cầu | Component ưu tiên |
|---|---|
| Command trong ứng dụng | `Button` |
| URL/web/email bên ngoài | `Link` |
| Boolean preference | `Switch` |
| Lựa chọn độc lập trong form | `Checkbox` |
| Một lựa chọn trong nhóm nhỏ | `RadioGroup` + `Radio` |
| Một lựa chọn trong danh sách dài | `Select` |
| Text input | `Input` + `InputState` |
| Nhóm lệnh phụ | `DropdownMenu` |
| Lệnh theo đối tượng/con trỏ | `ContextMenu` |
| Giải thích ngắn | `Tooltip` |
| Xác nhận hoặc form ngắn | `Dialog` / `AlertDialog` |
| Phân tách nhóm | `Separator` |

Không dùng `div().on_click(...)` để giả lập `Button`, `Checkbox`, `Switch`, `Select` hoặc menu. Không dùng một nhóm Button rời để giả lập `Select` nếu đây là một field selection có danh sách mở rộng.

### 4.2. Component chuẩn trước custom markup

Component chuẩn nên được ưu tiên vì đã chứa hoặc hỗ trợ:

- Focus behavior.
- Keyboard activation.
- Disabled state.
- Selected/checked state.
- Accessibility semantics.
- Popup dismissal.
- Consistent geometry trong cùng component family.

Chỉ tạo component mới khi component hiện có không thể biểu đạt đúng behavior hoặc semantic cần thiết. Khi tạo component mới, giữ public contract hẹp và tái sử dụng component chuẩn bên trong nếu có thể.

---

## 5. State, controlled values và event

### 5.1. Controlled component

Owner giữ source of truth. Component nhận giá trị hiện tại và phát callback khi người dùng muốn thay đổi.

```rust
Switch::new("auto-run-ocr")
    .checked(self.auto_run_ocr)
    .on_change(cx.listener(|view, value, _, cx| {
        view.auto_run_ocr = *value;
        cx.notify();
    }))
```

Không để component state và domain/settings state trở thành hai nguồn sự thật độc lập.

### 5.2. Mutation và notification

- Gọi `cx.notify()` sau mutation ảnh hưởng đến render.
- Gọi một lần sau khi cập nhật xong invariant liên quan.
- Dùng `cx.emit(...)` cho semantic event mà parent/consumer cần xử lý.
- Dùng `cx.subscribe(...)` hoặc `cx.observe(...)` khi lifetime callback cần gắn với Entity.
- Không gọi `cx.notify()` vô điều kiện trong `render`.
- Không đổi state, tạo entity, tạo subscription hoặc khởi chạy task trong `render`.

### 5.3. Stable identity

`ElementId` ảnh hưởng behavior và state. ID phải:

- Ổn định giữa các lần render.
- Duy nhất trong scope phù hợp.
- Gắn với domain identity khi row/item có identity nghiệp vụ.
- Không lấy từ label có thể dịch.
- Không lấy từ index nếu collection có thể sort/filter/insert/delete.
- Không tạo random ID mỗi lần render.

Ví dụ:

```rust
.id(format!("provider-{}", provider.id))
```

Selection cũng phải lưu theo domain ID, không lưu theo vị trí trong danh sách.

### 5.4. Action và pointer callback

- Dùng pointer callback cho behavior riêng của pointer.
- Dùng GPUI `Action` cho command cần keyboard shortcut, menu hoặc nhiều nguồn dispatch.
- Một command logic phải dùng chung giữa toolbar, menu và key binding.
- Bind key trước `cx.set_menus`, vì menu lấy keymap tại thời điểm gọi.
- Chỉ stop propagation khi child thực sự cần ngăn parent xử lý cùng event.

---

## 6. Form best practices

### 6.1. Cấu trúc một field

Một field nên có đủ:

```text
Label
Description/help text nếu cần
Control
Validation message khi invalid
```

Ví dụ:

```text
Minimum scan resolution
Reject scans below this resolution before OCR.

[ 150 ] DPI

Minimum scan resolution must be greater than zero.
```

Lỗi phải nằm gần field bị lỗi. Không chỉ hiện một thông báo chung ở cuối form nếu người dùng không biết field nào cần sửa.

### 6.2. Chọn control theo semantic

#### `Input`

Dùng cho text hoặc numeric value người dùng cần nhập trực tiếp.

- Dùng `Input` với `InputState`.
- Owner giữ domain value hoặc editor buffer rõ ràng.
- Parse và validate ở boundary.
- Không để InputState là source of truth thứ hai.

#### `Checkbox`

Dùng cho lựa chọn độc lập, đặc biệt khi:

- Có thể chọn nhiều option.
- Giá trị được submit cùng form.
- Không nhất thiết áp dụng ngay.

Ví dụ:

```text
[x] Include bounding-box coordinates
[x] Preserve original OCR text
```

#### `Switch`

Dùng cho preference hoặc capability toggle có semantics bật/tắt rõ ràng, đặc biệt khi thay đổi áp dụng ngay.

Ví dụ:

```text
Run OCR automatically                         [ ON ]
```

Không dùng `Switch` theo thói quen cho mọi boolean. Nếu form có staged draft và chỉ commit khi Save, phải thể hiện rõ switch đang sửa draft chứ chưa áp dụng committed state.

#### `RadioGroup` và `Radio`

Dùng khi số lựa chọn ít và người dùng cần thấy tất cả option cùng lúc.

```text
Theme
( ) Light  ( ) Dark  ( ) System
```

#### `Select`

Dùng cho một lựa chọn trong danh sách dài hoặc danh sách có thể mở rộng, khi không cần hiển thị toàn bộ option cùng lúc.

#### `Button`

Dùng cho submit, reset, cancel và command. Không dùng text trong `div` có click handler để thay thế.

### 6.3. Validation

Phân biệt ba lớp:

1. **Input constraint**
   - Giới hạn ký tự hoặc kiểu nhập.
   - Chặn input không thể parse nếu behavior của component cho phép.
2. **Domain validation**
   - Ràng buộc nghiệp vụ như DPI > 0, threshold trong range, HTTPS URL.
3. **Form-level validation**
   - Ràng buộc giữa nhiều field, ví dụ provider enabled nhưng chưa có credential.

Validation không được làm mất draft. Khi Save thất bại:

- Giữ nguyên draft.
- Hiển thị lỗi gần field hoặc trong vùng lỗi có liên kết rõ.
- Cho phép người dùng sửa và thử lại.

### 6.4. Submit và action

Form nên có action rõ ràng:

```text
[Reset] [Save Changes]
```

- Save là primary action của vùng form.
- Không cho submit lặp khi đang lưu.
- Khi save lỗi, giữ draft.
- Reset đưa draft về baseline đã commit.
- Cancel chỉ dùng khi có navigation hoặc dialog cần rời mà không commit.

---

## 7. Settings best practices

### 7.1. Tổ chức Settings theo nhóm nghiệp vụ

Không tạo một danh sách field dài không có cấu trúc. Chia settings theo nhóm mà người dùng hiểu được, ví dụ:

```text
OCR Engine & Recognition
Third-Party & Custom Providers
Preprocessing & Quality Thresholds
Export & Output Defaults
Appearance
Workspace Data
```

Mỗi section nên có:

- Section title.
- Description nếu cần.
- Các setting liên quan.
- Khoảng cách nhất quán.
- Divider giữa các row khi cần.

Tránh card lồng card. Thông thường chỉ cần một surface cho section, header và các row bên trong.

### 7.2. Settings row

Pattern mặc định:

```text
[Label + description]                         [Control]
```

```rust
h_flex()
    .w_full()
    .items_center()
    .justify_between()
    .gap_4()
    .child(
        v_flex()
            .flex_1()
            .min_w_0()
            .gap_1()
            .child(div().app_label_lg().child("Run OCR automatically"))
            .child(
                div()
                    .app_body_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Start recognition when a document is added."),
            ),
    )
    .child(
        Switch::new("auto-run-ocr")
            .checked(auto_run_ocr)
            .on_change(...),
    )
```

`div()` trong pattern trên chỉ phục vụ layout và text. Control semantic vẫn phải là `Switch`.

Trong row này, `v_flex()` chứa label/description là flexible child vì đó là vùng nhận không gian còn lại; `Switch` là semantic control có geometry riêng. Đây là convention layout của repository, không phải guarantee chung rằng mọi built-in component sẽ tự shrink hoặc grow đúng theo parent. Chỉ đặt flex modifier lên `Input`, `Select`, `Button`, `Switch` hoặc control khác khi specification yêu cầu control đó co/giãn và đã kiểm tra geometry, focus ring, disabled/error state ở kích thước hẹp.

Chi tiết về main/cross axis, sizing modifier và built-in control nằm trong [Layout contract](gpui-kit-components-reference.md#layout-contract).

### 7.3. Immediate settings và staged settings

Đây là ranh giới phải xác định trước khi implement.

#### Immediate setting

Thay đổi được áp dụng ngay:

1. Update committed state.
2. Áp dụng behavior.
3. Notify UI.
4. Nếu persistence lỗi, rollback hoặc hiển thị trạng thái lỗi rõ ràng.

Ví dụ phù hợp:

- Theme.
- Một số preference không cần batch save.

#### Staged setting

Thay đổi chỉ được commit khi Save:

1. Update `SettingsDraft`.
2. Không đổi `SettingsStore` snapshot.
3. Đánh dấu dirty.
4. Enable Save.
5. Validate khi Save.
6. Nếu lỗi, giữ draft.
7. Nếu thành công, commit snapshot và tăng revision.

Với project này, `SettingsView` hiện sở hữu `draft` và `baseline`, còn `SettingsStore` sở hữu committed snapshot. Các handler phải giữ đúng boundary này.

Không trộn semantics immediate và staged một cách ngầm định trong cùng một form.

### 7.4. Mapping settings phổ biến

| Setting | Component thường phù hợp |
|---|---|
| Theme với 3 mode | `RadioGroup` + `Radio` |
| Recognition model dài hoặc có thể mở rộng | `Select` |
| Language ít option và cần thấy cùng lúc | `RadioGroup`; nếu danh sách mở rộng thì `Select` |
| Auto-run OCR | `Switch` nếu immediate; staged toggle nếu chỉ commit khi Save |
| Bounding-box overlay | `Switch` hoặc `Checkbox` tùy apply semantics |
| Minimum DPI | `Input` numeric; stepper chỉ khi step cố định và có lý do UX |
| Confidence threshold | `Input` numeric với domain range |
| Output tab nhỏ | `RadioGroup` |
| JSON formatting nhỏ | `RadioGroup` |
| Include coordinates | `Checkbox` cho staged export option; `Switch` nếu immediate |
| Provider enabled | `Switch` nếu toggle capability; staged semantics phải rõ |

### 7.5. Provider settings và credential boundary

Provider form có thể gồm:

```text
Provider name       [ Input ]
Protocol            [ Select ]
Base URL            [ Input ]
Model ID            [ Input ]
API key             [ Configure credential ]
Enabled             [ Switch ]
```

Credential phải nằm ngoài settings snapshot/draft:

- Không serialize API key vào settings.
- Không đưa API key vào event payload.
- Không log API key hoặc raw credential.
- UI chỉ hiển thị trạng thái như `API key configured`.
- Credential flow nên dùng dialog hoặc boundary riêng.
- Input secret phải có sensitive/masking behavior.
- Provider list dùng domain ID ổn định, không dùng index.

---

## 8. Theme, style và layout

### 8.1. Theme token

- Màu ứng dụng lấy từ `cx.theme()`.
- Không hard-code `hex`, `rgb`, `rgba`, `hsla` trong application view.
- Nếu thiếu semantic color, bổ sung token ở theme layer.
- Kiểm tra custom surface trong light, dark và theme khác.
- Không rẽ nhánh màu bằng `is_dark()` khi có thể biểu diễn bằng semantic theme token.

### 8.2. Spacing, sizing và radius

- Dùng scale spacing nhất quán.
- Ưu tiên helper theo rem như `p_2()`, `gap_3()`, `w_64()`, `text_sm()` hoặc helper của design system project.
- Chỉ dùng raw pixel cho geometry vật lý, raster hoặc trường hợp có lý do rõ ràng.
- Padding thuộc component; gap giữa component thuộc parent.
- Tránh cộng hai lần inset.
- Radius lấy từ theme/design token.
- Không sửa alignment bằng các offset pixel rời rạc nếu vấn đề thuộc grid hoặc component chung.

### 8.3. Flex và scroll

Chi tiết API và code mẫu nằm trong [Layout contract](gpui-kit-components-reference.md#layout-contract). Các quy tắc rút gọn dưới đây là contract cần kiểm tra trước khi thêm flex modifier hoặc scroll behavior.

#### Flex axis và alignment

- `h_flex()` có main axis ngang và cross axis dọc; mặc định căn child ở giữa theo cross axis.
- `v_flex()` có main axis dọc và cross axis ngang; mặc định stretch child theo chiều ngang.
- `justify_*` phân bố child trên main axis; `items_*` căn child trên cross axis.
- `gap_*` là spacing giữa child của parent; padding thuộc container/component phù hợp.
- `items_stretch()` dùng khi row cần stretch child theo cross axis.

#### Flex sizing

- `flex_1()` là grow + shrink với zero basis; không thay thế `min_w_0()` hoặc `min_h_0()`.
- `flex_grow_1()` chỉ cho phép grow và không tự giải quyết intrinsic minimum.
- `flex_shrink_0()` giữ kích thước của rail, icon group hoặc action group khi không được phép co.
- `flex_none()` tắt cả grow và shrink cho element có sizing cố định.
- Dùng `min_w_0()` cho flexible child cần co theo chiều ngang và `min_h_0()` cho flexible child cần co theo chiều dọc. Đặt min reset ở từng flexible boundary trung gian khi cần.
- Không dùng `flex_1()` cho mọi child để lấp khoảng trống. Xác định rõ work area nào là flexible trước.

#### Built-in control và wrap

- Parent chịu trách nhiệm phân bố control; built-in component giữ semantic và geometry mặc định của nó.
- Không áp `flex_1()`, `flex_grow_*()` hoặc `flex_shrink_*()` lên `Button`, `Input`, `Switch`, `Select` hay control khác chỉ để lấp khoảng trống.
- Quy tắc text group flexible và semantic control giữ geometry là convention của repository, không phải guarantee chung của component API.
- Dùng `flex_nowrap()` cho toolbar, Settings row và control row cần giữ một hàng ổn định.
- Chỉ dùng `flex_wrap()` khi thiết kế cho phép control xuống dòng; phải kiểm tra label dài, error text, input và menu trigger ở kích thước hẹp.

#### Scroll và overflow

- Scroll owner phải có bounded width/height từ parent; column flexible child thường cần `.flex_1().min_h_0()`.
- Mỗi vùng scroll chỉ có một owner; tránh nested scroll vô tình.
- Raw scroll pane đo direct child theo scroll axis. `size_full()` hoặc percentage sizing trên scroll axis có thể làm collapse scroll range; dùng content-sized child hoặc `Scrollable` phù hợp.
- `overflow_hidden()` chỉ clip, không tạo scrolling.
- Dùng `Scrollable`, `VirtualList`, `Table` hoặc `DockArea` đúng mục đích thay vì tự dựng behavior tương tự bằng nhiều `div`.
- Collection lớn phải virtualize.
- Selection của collection lớn lưu theo domain ID.

### 8.4. Typography và icon

- Dùng font UI thống nhất của project.
- Monospace dành cho code, identifier, shortcut và số cần căn thẳng.
- Icon hỗ trợ label, không thay label cho action khó đoán.
- Icon-only button phải có accessible name.
- Không dùng tracking hoặc uppercase quá mức làm giảm khả năng đọc.

---

## 9. Interaction, focus và accessibility

### 9.1. Focus

- Mọi action phải dùng được bằng keyboard.
- Focus ring phải nhìn thấy.
- Không để `overflow_hidden()` cắt focus ring nếu có thể tránh.
- Khi mở overlay, chuyển focus hợp lý.
- Khi đóng overlay, trả focus về trigger hoặc target hợp lệ.
- Không request focus vô điều kiện trong `render`.
- Modal phải trap focus.
- Overlay lồng nhau đóng từ lớp trên cùng.

### 9.2. Control states

Mỗi control tương tác quan trọng cần được thiết kế và kiểm tra cho:

- Rest.
- Hover.
- Pressed/active.
- Focus/focus-visible.
- Selected/checked.
- Disabled.
- Loading.
- Error.
- Open/expanded nếu có popup.

Không dùng hover làm con đường duy nhất tới action quan trọng.

### 9.3. Accessibility

- Control có accessible name.
- Icon-only button có tên truy cập.
- Không truyền tải state bằng màu duy nhất.
- Phân biệt disabled với readonly.
- Validation error nằm gần control.
- Test accessibility tree cùng với state nghiệp vụ.
- Không thêm `aria_label` chỉ để query test pass nếu UI chưa có semantic đúng.

---

## 10. Async và side effects

- Khởi chạy task từ event handler, lifecycle hook hoặc method có tên, không từ `render`.
- Dùng background executor cho OCR, parse file và computation nặng.
- Mutation Entity phải quay về context phù hợp.
- Giữ task handle trên owner khi task có thể cần cancel.
- Dùng weak entity để task không giữ view đã đóng sống lại.
- Xử lý lỗi có thể khắc phục trong UI, không chỉ log.
- Mô hình hóa state rõ ràng: `idle`, `loading`, `loaded`, `failed`, `cancelled` khi cần.
- Giữ dữ liệu cũ trong lúc refresh nếu dữ liệu vẫn dùng được.
- Gắn request với revision/document/selection identity để loại stale result.
- Chặn submit trùng khi request đang chạy.

---

## 11. Testing best practices

### 11.1. Chọn tầng test

| Behavior | Tầng test |
|---|---|
| Parse, normalize, validation, pure state transition | `#[test]` |
| Entity, action, subscription, async task | `#[gpui_kit::test]` + `TestAppContext` |
| Focus, keyboard, pointer, layout, render | Visual/UI integration test |
| Pixel output | Offscreen renderer/pixel test riêng |
| Native window, IME, OS integration | Platform-specific test |
| Workflow đang chạy | `gpui_kit::driver` khi phù hợp |

Chọn tầng thấp nhất đủ chứng minh behavior. Không dùng screenshot để chứng minh pure validation, và không dùng pure unit test để thay thế focus/layout test.

### 11.2. Test dependency và import

Dùng cùng source/version của GPUI-Kit với dependency chính, bật `test-support` trong dev-dependency.

```toml
[dev-dependencies]
gpui-kit = { workspace = true, features = ["test-support"] }
```

Import tường minh trong test. Tránh `use gpui_kit::*;` nếu làm macro `test` che `#[test]` chuẩn.

### 11.3. Context, Window và Root

- `#[gpui_kit::test]` cung cấp GPUI test context.
- Gọi `cx.update(gpui_kit::init)` khi test dùng component library.
- Dùng `TestAppContext::update_window` để thao tác window.
- Mở window với `Root` nếu view có overlay, dialog, sheet, notification hoặc tooltip.
- Không redraw root entity trong cùng callback nơi handle đã mượn root không phù hợp.

### 11.4. Render frame và query

Render frame trước query đầu tiên và sau các thay đổi bên ngoài về:

- State.
- Focus.
- Resize.
- Scale factor.

```rust
cx.update_window(handle.into(), |_, window, cx| {
    window.render_frame(cx);
    window.click("save", cx);
    assert_eq!(window.find("status").value(), Some("Saved"));
});
```

Sau mỗi interaction làm đổi state, lấy snapshot/query mới. Snapshot cũ không tự cập nhật.

### 11.5. Stable ID và scope

- Gắn ID ổn định bằng constructor hoặc `.id(...)`.
- Dùng ID domain ổn định cho row/control.
- Dùng `window.within("dialog")` khi ID lặp lại trong nhiều scope.
- `find` dùng khi target bắt buộc tồn tại.
- `try_find` dùng khi target có thể không tồn tại.
- `find_all` phản ánh vị trí hiện tại, không phải thứ tự nghiệp vụ.
- `find_by_label` match accessibility label chính xác, không phải text pixel tùy ý.
- Native `div` cần `.test_support()` để đăng ký cho query khi phù hợp.
- Với custom focus element, gọi `.test_support()` trước `.track_focus(&handle)`.

### 11.6. Interaction

Dùng interaction helper phát event GPUI thật:

- `click`
- `click_at`
- `click_with_modifiers`
- `right_click`
- `double_click`
- `hover`
- `scroll`
- `drag_to`
- `press`
- `input`

Lưu ý:

- `input()` gõ vào input đang focus; không tự focus và không tự replace toàn bộ value.
- `press("backspace", cx)` gửi key event, không chèn text.
- Click có thể thất bại do clipping, overlay hoặc hit testing.
- Với disabled control, thử thao tác thật rồi xác nhận state/result không đổi.
- `disabled() == None` không chứng minh control đang enabled.

### 11.7. Async và queued action

- Rời `update_window` trước khi chờ deferred work.
- Dùng `wait_for` với timeout hữu hạn.
- Không dùng `sleep` để đồng bộ test.
- Với `dispatch_action`, để action hoàn thành trước khi đọc dữ liệu mà action cập nhật.
- Test cancellation, failure, stale result và duplicate submission khi workflow có async.

### 11.8. Snapshot và accessibility tree

`ElementSnapshot` là snapshot immutable sau frame đã paint. Query các thuộc tính phù hợp:

- `role`
- `path`
- `bounds`
- `visible`
- `focused`
- `disabled`
- `label`
- `description`
- `placeholder`
- `value`
- `checked`
- `indeterminate`
- `selected`
- `expanded`

Các thuộc tính boolean/accessibility có thể là `Option`; `None` nghĩa là không có dữ liệu, không mặc định là `false`.

Assert cả:

1. Native control/accessibility state.
2. State và kết quả nghiệp vụ của application.

Không thêm accessibility attribute giả chỉ để làm test pass.

---

## 12. Checklist trước khi hoàn tất một thay đổi GPUI-Kit

### Architecture và state

- [ ] State có một owner rõ ràng.
- [ ] Đã chọn đúng `RenderOnce` hoặc `Render`.
- [ ] Không tạo Entity/task/subscription trong `render`.
- [ ] Controlled component không tạo source of truth thứ hai.
- [ ] Subscription/task có lifetime owner phù hợp.
- [ ] Async có cancellation hoặc stale-result strategy khi cần.

### Component

- [ ] Đã kiểm tra component GPUI-Kit có sẵn trước khi dùng custom markup.
- [ ] Không dùng `div().on_click(...)` để giả lập semantic control.
- [ ] Button, Input, Checkbox, Switch, RadioGroup, Select và menu được chọn theo đúng semantics.
- [ ] Icon-only control có accessible name.
- [ ] ID ổn định theo domain identity.

### Design

- [ ] Màu lấy từ `cx.theme()`.
- [ ] Không hard-code màu, radius, spacing hoặc geometry nếu đã có token/helper.
- [ ] Đã xác định main axis/cross axis; `justify_*` và `items_*` được dùng đúng trục.
- [ ] Flexible child có `min_w_0()`/`min_h_0()` ở đúng boundary.
- [ ] Fixed rail hoặc action group có `flex_shrink_0()` khi cần giữ geometry.
- [ ] Không áp flex modifier tùy tiện lên built-in control.
- [ ] `gap_*` đặt ở parent; không dùng offset pixel để sửa hierarchy layout.
- [ ] `flex_wrap()` chỉ dùng khi thiết kế cho phép xuống dòng; nếu không dùng `flex_nowrap()`.
- [ ] Scroll có bounded size và owner duy nhất.
- [ ] `overflow_hidden()` chỉ dùng để clip/boundary, không dùng thay scrolling.
- [ ] Đã kiểm tra light/dark, resize, zoom và content dài.
- [ ] Có rest, hover, focus, selected, disabled, loading và error state phù hợp.

### Form và Settings

- [ ] Mỗi field có label.
- [ ] Description/help và validation ở gần control.
- [ ] Đã xác định immediate hay staged semantics.
- [ ] Save không submit lặp.
- [ ] Save lỗi giữ draft.
- [ ] Reset trả về baseline rõ ràng.
- [ ] Credential/secret nằm ngoài settings snapshot, event và log.

### Testing

- [ ] Pure logic có `#[test]`.
- [ ] Entity/action/subscription/async có GPUI test khi cần.
- [ ] UI test render production view.
- [ ] Frame được render trước query và sau thay đổi liên quan.
- [ ] Interaction phát event GPUI thật.
- [ ] Disabled behavior được test bằng interaction.
- [ ] Empty/loading/error/cancelled state được bao phủ.
- [ ] Focus và keyboard được kiểm tra khi có tương tác.
- [ ] Accessibility tree được kiểm tra phù hợp.
- [ ] Đã chạy format, Clippy và targeted tests.

---

## 13. Anti-patterns

Tránh các pattern sau:

- Dùng `div()` làm Button, Checkbox, Switch hoặc Select.
- Tạo task, entity hoặc mutation đáng kể trong `render`.
- Dùng random/index-based ID cho item có domain identity.
- Hard-code màu hoặc spacing trong view application.
- Lồng nhiều scroll container không chủ đích.
- Dùng `overflow_hidden()` như thể nó tạo scrolling.
- Dùng `flex_1()`/`flex_grow_*()`/`flex_shrink_*()` tùy tiện lên built-in control để lấp khoảng trống.
- Dùng `flex_wrap()` để che lỗi sizing hoặc thiếu bounded size.
- Lồng card trong card chỉ để tạo hierarchy.
- Dùng hover làm lối duy nhất tới action quan trọng.
- Dùng primary variant cho mọi button.
- Dùng tooltip để thay label hoặc giải thích behavior bắt buộc.
- Dùng `aria_label` giả để query test.
- Dùng `sleep` cho async test.
- Đọc snapshot cũ sau interaction mà không render/query lại.
- Giữ API key trong settings, event, view state hoặc log.
- Coi compile pass là bằng chứng UI đã đúng.
- Chỉ kiểm tra screenshot lý tưởng mà bỏ qua keyboard, focus, disabled, error, zoom và theme.
