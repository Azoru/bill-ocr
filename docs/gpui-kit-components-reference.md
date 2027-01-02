# GPUI-Kit Components Reference

> Tài liệu tham chiếu component GPUI-Kit cho repository này.
>
> Nguồn chính: [GPUI-Kit Components](https://gpui-kit.com/component/)
>
> Workspace hiện sử dụng `gpui-kit 1.2.0`. Nội dung được sắp xếp theo navigation của trang Components và được đối chiếu với bốn nhóm tổng quan của trang: Basic Components, Form Components, Layout Components và Advanced Components.
>
> Tài liệu này mô tả component và pattern được tài liệu hóa. Trước khi implement, vẫn phải kiểm tra chữ ký API trong đúng version/source crate đang dùng; không suy ra module path hoặc API mới chỉ từ tên component trên website.

## 1. Cách sử dụng tài liệu này

### 1.1. Quy tắc component-first

Trước khi dùng `div()` cho một phần tử tương tác:

1. Xác định semantic của phần tử.
2. Tìm component tương ứng trong tài liệu này và source crate.
3. Dùng component có sẵn nếu nó biểu đạt đúng behavior.
4. Chỉ dùng `div()` cho layout, grouping, label, description hoặc visual surface.
5. Không tự tái tạo focus, keyboard, disabled, selection, dismissal hoặc accessibility behavior bằng pointer handler thủ công.

Mapping nhanh:

| Nhu cầu | Component ưu tiên |
|---|---|
| Command trong ứng dụng | `Button` |
| URL/web/email bên ngoài | `Link` |
| Boolean preference | `Switch` |
| Lựa chọn độc lập trong form | `Checkbox` |
| Một lựa chọn trong nhóm nhỏ | `RadioGroup` + `Radio` |
| Một lựa chọn trong danh sách dài | `Select` |
| Text một dòng | `Input` |
| Text nhiều dòng | `Textarea` |
| Numeric value | `NumberInput` |
| Lệnh phụ | `DropdownMenu` / `Menu` |
| Lệnh theo đối tượng | `ContextMenu` |
| Giải thích ngắn | `Tooltip` |
| Form overlay | `Dialog` / `Sheet` |
| Phân tách nhóm | `Separator` |
| Collection lớn | `VirtualList` / `List` / `DataTable` |

### 1.2. Quy tắc đối chiếu API

- Tên component trên website không đảm bảo module path trong crate.
- Ưu tiên public API được tài liệu hóa và source của version `1.2.0`.
- Một số ví dụ trên website có thể khác tên builder giữa các trang; ví dụ trang Form có cả `.column(2)` trong ví dụ và `.columns(2)` trong API description. Phải xác minh chữ ký thật trước khi copy.
- Component thường là controlled component: owner giữ state, component phát callback, owner cập nhật state rồi gọi `cx.notify()`.
- ID phải ổn định và duy nhất trong scope phù hợp.

<a id="layout-contract"></a>

### 1.3. Layout contract: flex, sizing và scroll

Các ví dụ dưới đây được đối chiếu từ [Style](https://gpui-kit.com/docs/style/), [Coding Guides](https://gpui-kit.com/docs/coding-guides/) và [Design Guides](https://gpui-kit.com/docs/design-guides/). Đây là pattern layout; trước khi implement vẫn phải kiểm tra public API trong đúng version `gpui-kit` của workspace.

#### Trục layout và alignment

| Container | Main axis | Cross axis |
|---|---|---|
| `h_flex()` | Ngang | Dọc |
| `v_flex()` | Dọc | Ngang |

- `justify_*` phân bố hoặc căn chỉnh child trên **main axis** của cả `h_flex()` và `v_flex()`.
- `items_*` căn chỉnh child trên **cross axis** của cả `h_flex()` và `v_flex()`.
- `h_flex()` mặc định căn child ở giữa theo cross axis; dùng `items_stretch()` khi child cần stretch rõ ràng.
- `v_flex()` mặc định stretch child theo chiều ngang; dùng `items_start()`/`items_center()`/`items_end()` khi column không nên stretch.
- `gap_*` là khoảng cách giữa các child của parent; không dùng gap để thay padding của container hoặc spacing nội bộ của built-in component.
- Chọn alignment theo layout contract trước khi thêm modifier lên child. Không dùng đồng thời nhiều modifier trái mục đích chỉ để sửa một lỗi visual.

Ví dụ row căn giữa theo chiều dọc và phân tách hai phía:

```rust
h_flex()
    .items_center()
    .justify_between()
    .gap_2()
    .child(label)
    .child(control)
```

Ví dụ root layout với rail cố định và vùng làm việc co giãn:

```rust
h_flex()
    .items_stretch()
    .size_full()
    .child(
        nav
            .w_64()
            .flex_shrink_0(),
    )
    .child(
        content
            .flex_1()
            .min_w_0()
            .min_h_0(),
    )
```

#### Flex sizing

| Modifier | Vai trò | Dùng cho |
|---|---|---|
| `flex_1()` | Grow và shrink để nhận phần không gian còn lại | Work area, content pane, text group |
| `flex_grow_1()` | Cho phép child grow | Child cần mở rộng nhưng vẫn giữ sizing/shrink contract riêng |
| `flex_shrink_0()` | Không cho child bị co | Sidebar, rail, icon group, action group |
| `flex_none()` | Không grow và không shrink | Element có kích thước cố định |
| `min_w_0()` | Cho phép child co theo chiều ngang | Text/content trong horizontal flex |
| `min_h_0()` | Cho phép child co theo chiều dọc | Content/scroll region trong vertical flex |

`flex_1()` là grow + shrink với zero basis; nó không thay thế `min_w_0()` hoặc `min_h_0()`. `flex_grow_1()` chỉ cho phép grow và không tự giải quyết intrinsic minimum hoặc nội dung quá dài. Khi child có nội dung dài hoặc nằm trong vùng scroll, cần đặt min reset ở từng flexible boundary trung gian để child thực sự được phép co.

Các modifier trên đây mô tả layout contract của element, không phải lý do để mọi child đều trở thành flexible. Xác định sizing contract của parent và child trước khi chọn modifier.

Không đặt `flex_1()` lên mọi child để lấp khoảng trống. Trước tiên xác định child nào là flexible work area; rail, icon, button group và control có geometry riêng thường phải giữ kích thước ổn định.

#### Wrap và fixed geometry

- Dùng `flex_nowrap()` cho toolbar, Settings row và control row cần giữ một hàng ổn định.
- Chỉ dùng `flex_wrap()` khi thiết kế cho phép control xuống dòng.
- Khi bật wrap, phải kiểm tra chiều cao row, label dài, error text, input và menu trigger; không giả định mọi built-in component có thể wrap mà không đổi geometry.
- Không dùng wrap để che việc thiếu `min_w_0()`, bounded size hoặc hierarchy flexible child sai.

Ví dụ layout có thể cho các item xuống dòng:

```rust
h_flex()
    .flex_wrap()
    .gap_2()
    .children(items)
```

#### Built-in component trong flex layout

Parent chịu trách nhiệm phân bố các control; built-in component giữ semantic, interaction và geometry mặc định của chính nó.

- Áp `flex_1()`, `flex_grow_*()` hoặc `flex_shrink_*()` lên built-in control chỉ khi specification yêu cầu control đó co/giãn.
- Không thêm flex modifier vào `Button`, `Input`, `Switch`, `Select` hoặc control tương tự chỉ để “lấp chỗ trống”. Thông thường text group hoặc field wrapper mới là flexible child.
- `Switch`, `Checkbox`, icon và action group trong Settings row thường là non-shrinking child; `Input`/`Select` chỉ grow khi field được thiết kế để chiếm phần còn lại. Đây là convention layout của repository, không phải guarantee chung về flex sizing của từng component.
- Các trang component không định nghĩa một contract chung rằng built-in control sẽ tự wrap, grow hoặc shrink theo parent. Nếu control phải co/giãn, phải kiểm tra cả label, focus ring, disabled/error state và geometry ở kích thước cửa sổ hẹp.

Pattern Settings row an toàn:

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
            .child(label)
            .child(description),
    )
    .child(
        Switch::new("setting-toggle")
            .checked(enabled),
    )
```

#### Scroll và overflow

- Mỗi vùng scroll chỉ có một owner.
- Scroll owner phải có bounded width/height từ parent; `flex_1()` trong column thường đi cùng `min_h_0()`.
- Child trung gian giữa parent và scroll owner có thể cũng cần `min_w_0()`/`min_h_0()` để không ngăn việc co.
- Với raw scroll pane, direct child được đo theo scroll axis; nội dung dùng `size_full()` hoặc kích thước phần trăm trên trục cuộn có thể làm collapse scroll range. Dùng content-sized child hoặc abstraction `Scrollable` khi phù hợp.
- `overflow_hidden()` chỉ cắt nội dung; nó không tạo scroll.
- Ưu tiên `Scrollable`, `VirtualList`, `Table` hoặc component scroll chuyên dụng khi component đó đã cung cấp behavior cần thiết.
- Không tạo nested scroll chỉ để sửa lỗi kích thước; xác định đúng vùng cần cuộn trước.

Pattern vùng nội dung có kích thước bị giới hạn:

```rust
div()
    .w_full()
    .h(px(560.))
    .max_h_full()
    .child(
        div()
            .size_full()
            .min_h_0()
            .overflow_hidden()
            .child(
                TextView::markdown(content)
                    .size_full()
                    .px_4()
                    .scrollable(true),
            ),
    )
```

`overflow_hidden()` trong pattern trên chỉ tạo boundary để child không tràn ra ngoài; khả năng scroll do `TextView`/scroll abstraction sở hữu. Không thay `.scrollable(true)` bằng `overflow_hidden()`.

---

## 2. Navigation và category

Trang Components có các khu vực chính:

1. Basic Components
2. Form Components
3. Layout Components
4. Advanced Components

Navigation sidebar cũng có các mục bổ sung như `AlertDialog`, `Empty`, `Focus Trap`, `GroupBox`, `HoverCard`, `Input Group`, `Settings`, `Shimmer`, `Table`, `TitleBar` và các component khác. Các mục dưới đây giữ thứ tự navigation và ghi category tương ứng khi trang tổng quan có phân loại.

---

# 3. Basic Components

## 3.1. Accordion

**Mục đích:** Panel nội dung có thể mở hoặc thu gọn.

**Pattern/API:**

- `Accordion::new(id)`.
- Thêm item bằng builder `item(...)` với title và content.
- `.multiple(true)` cho phép nhiều item mở đồng thời.
- `.bordered(true)` bật border.
- Hỗ trợ sizing và `.disabled(true)`.
- Callback toggle nhận các index đang mở.

**State và interaction:**

- State mở/đóng do component hoặc owner theo pattern của API.
- ID phải ổn định nếu nội dung hoặc item được render lại.

**Lưu ý:** Dùng cho disclosure nội dung; không dùng thay cho navigation hoặc menu.

## 3.2. Alert

**Mục đích:** Hiển thị thông báo `info`, `success`, `warning` hoặc `error`.

**Pattern/API:**

- `Alert::new(...)` hoặc helper `info`, `success`, `warning`, `error`.
- Builder `.title(...)`, `.icon(...)`, `.banner(...)`, `.on_close(...)`, `.visible(...)`.
- Có thể render Markdown thông qua `TextView`/`markdown(...)`.

**State và interaction:**

- Visibility và close state có thể được owner điều khiển.
- Banner trải rộng và thường không hiển thị title.

**Form/Settings:** Có thể dùng để báo lỗi form tổng quát, nhưng lỗi field vẫn nên đặt cạnh field thay vì chỉ dùng Alert.

## 3.3. Attachment

**Mục đích:** Trình bày file hoặc media với preview, metadata và action tùy chọn.

**Pattern/API:**

- `Attachment::new()`.
- `.media(...)`, `.content(...)`, `.actions(...)`.
- `AttachmentMedia` hỗ trợ `.src(...)` hoặc child element.
- `AttachmentContent` hỗ trợ title và description.
- `AttachmentGroup` xếp attachment theo hàng cuộn ngang.

**State:** Có các trạng thái `Pending`, `Uploading`, `Processing`, `Failed`, `Complete`; có thể hiển thị progress.

**Interaction:**

- Remove, retry hoặc click phải do app quản lý.
- Callback nên truyền domain ID của file/attachment.
- Retry chỉ phù hợp với trạng thái failed.
- Group không tự quản lý selection, reorder hoặc preview.

**Accessibility:** Dùng text hiển thị tên file; action dùng `Button`/`Link` có nhãn, không dựa chỉ vào màu hoặc hover.

## 3.4. Avatar

**Mục đích:** Hiển thị ảnh đại diện, fallback bằng initials hoặc icon.

**Pattern/API:**

- `Avatar::new()` với `.src(...)`, `.name(...)`, `.placeholder(...)`.
- Preset size hoặc `.with_size(...)`.
- `AvatarGroup::new()` với `.child(...)`, `.children(...)`, `.limit(...)`, `.ellipsis(...)`.

**State:** Fallback phụ thuộc ảnh, tên hoặc placeholder. `AvatarGroup` giới hạn số avatar hiển thị.

**Lưu ý:** Dùng tương phản đạt yêu cầu theme; avatar không nên là nơi duy nhất truyền tải identity quan trọng.

## 3.5. Badge

**Mục đích:** Hiển thị count, dot trạng thái hoặc icon trên một element khác.

**Pattern/API:**

- `Badge::new()`.
- `.count(n)`, `.dot()`, `.icon(...)`, `.child(...)`, `.max(n)`.
- Có size và color variant.

**State:**

- Count bằng 0 có thể ẩn numeric badge.
- Số lớn mặc định rút gọn, ví dụ `99+`.
- Dot và icon vẫn có thể hiển thị độc lập.

**Lưu ý:** Badge phù hợp cho trạng thái, số lượng hoặc phân loại cần quét nhanh; không biến mọi metadata thành badge.

## 3.6. Bubble

**Mục đích:** Primitive trình bày bề mặt hội thoại.

**Pattern/API:**

- `Bubble::new().child(...)`.
- `BubbleContent`.
- Alignment `Start`/`End`.
- Variant, `BubbleGroup`, `BubbleReactions`.

**State và interaction:** Bubble không sở hữu message, reaction hoặc action. App dùng `Button`, `Link`, `Collapsible`, `Tooltip` hoặc `Popover` cho tương tác.

## 3.7. Button

**Mục đích:** Command/action trong ứng dụng.

**Pattern/API:**

- `Button::new(id)`.
- `.label(...)`, `.on_click(...)`, `.icon(...)`.
- Traits `ButtonVariants`, `Sizable`, `Disableable`, `Selectable`.
- `ButtonGroup` cho lựa chọn một hoặc nhiều button.
- Hỗ trợ tooltip, caret, loading, selected và disabled.

**Variants:** `primary`, `secondary` mặc định, `danger`, `warning`, `success`, `info`, `ghost`, `link`, `text`.

**State và interaction:**

- Loading thay icon thông thường bằng spinner.
- Selected/disabled phải được render bằng semantic state của component.
- Disclosure button nên dùng `.track_focus(...)` và `.aria_expanded(...)` khi phù hợp.

**Lưu ý:**

- Dùng `Button` cho command, không dùng `div().on_click(...)`.
- Không dùng `primary` cho mọi action.
- Label phải mô tả kết quả hoặc command, không mô tả thao tác chuột.
- Icon-only button phải có accessible name.

## 3.8. Calendar

**Mục đích:** Chọn một ngày hoặc date range.

**Pattern/API:**

- `CalendarState::new(...)`.
- `Calendar::new(&state)`.
- `set_date`, `number_of_months`.
- `disabled_matcher`, `year_range`, timezone.
- Event `CalendarEvent::Selected`.

**State và interaction:** Hỗ trợ date/range selection, tháng/năm, disabled dates và keyboard navigation.

**Lưu ý:** Dùng component thay vì tự dựng calendar grid; kiểm tra timezone và date boundary ở domain layer.

## 3.9. Carousel

**Mục đích:** Nội dung cuộn snap theo chiều ngang/dọc.

**Pattern/API:**

- Chia sẻ `CarouselState` giữa `Carousel`, `CarouselContent`, `CarouselItem` và controls.
- Item count trong state phải khớp số item trực tiếp.
- Previous/Next/Pagination.
- Axis, looping, selected index.
- Event `CarouselEvent::Change(index)`.

**Interaction:** Arrow keys, Home/End, mouse/trackpad snap; hỗ trợ loop.

**Accessibility:** Có label cho vùng và vị trí item; root nhận keyboard focus; tôn trọng reduced motion.

## 3.10. Chart

**Mục đích:** Hiển thị line, bar, area, scatter, pie, radar, radial bar, candlestick hoặc Sankey chart.

**Pattern/API:**

- Khởi tạo chart với data.
- Accessor `.x(...)`, `.y(...)`, `.value(...)`, `.band(...)`.
- Cấu hình axis, domain, label, color, interpolation và size.
- Tooltip và hover highlight có thể bật mặc định.
- `.interactive(false)` để tắt interaction.
- ID dùng cho hover/cache.

**Lưu ý:** Dùng token theme cho màu chart; tôn trọng reduced motion; không dùng chart để thay thế bảng khi người dùng cần so sánh giá trị chính xác.

## 3.11. Checkbox

**Mục đích:** Lựa chọn độc lập, bật/tắt option và indeterminate state.

**Pattern/API:**

- `Checkbox::new(id)`.
- `.label(...)`, `.checked(...)`, `.indeterminate(...)`.
- `.accessibility_label(...)`, `.tab_index(...)`, `.tab_stop(...)`.
- `.on_change(...)` để owner cập nhật state và notify.

**State:** `checked`, `unchecked`, `indeterminate`, `disabled`.

**Accessibility:** Checkbox không có visible label cần `.accessibility_label(...)`; indeterminate phải được công bố là mixed.

**Form/Settings:** Phù hợp option độc lập, đặc biệt với staged form option. Không có binding hoặc validation tự động; app phải quản lý.

## 3.12. Clipboard

**Mục đích:** Nút copy một giá trị cố định hoặc động.

**Pattern/API:**

- `Clipboard::new(id)`.
- `.value(...)` hoặc `.value_fn(...)`.
- `.label(...)`, `.accessibility_label(...)`, `.on_copied(...)`.

**State:** Sau copy thành công có thể đổi icon sang check; `value_fn` tính giá trị tại thời điểm thao tác.

**Accessibility:** Nếu không đặt label, tên mặc định là Copy; có thể override accessible name.

## 3.13. Collapsible

**Mục đích:** Mở/thu gọn nội dung.

**Pattern/API:**

- `Collapsible::new()`.
- `.open(...)`, `.child(...)`, `.content(...)`, `.motion_id(...)`.

**State:** App có thể quản lý boolean. Có `motion_id` thì content được giữ mounted để đo và animate; không có thì có thể mount/unmount tức thời.

## 3.14. DropdownButton

**Mục đích:** Một button thực hiện action chính và phần caret mở menu phụ.

**Pattern/API:**

- `DropdownButton::new(id)`.
- `.button(Button::new(...))`.
- `.dropdown_menu(...)` hoặc `.dropdown_menu_with_anchor(...)`.
- Có thể đổi `menu_accessibility_label`.

**Accessibility:** Caret có tên mặc định `More options` nếu không override.

**Lưu ý:** Dùng cho split action; nếu chỉ cần chọn một giá trị, cân nhắc `Select` thay vì DropdownButton.

## 3.15. Icon

**Mục đích:** Render SVG từ asset path hoặc bytes.

**Pattern/API:**

- `Icon::new(name)`.
- `Icon::empty().path(...)` hoặc `.data(...)`.
- Preset size hoặc `.with_size(...)`.
- `.text_color(...)`, `.rotate(...)`, `.transform(...)`.

**Lưu ý:** Icon hỗ trợ label; không thay label cho command khó đoán. Icon-only control cần accessible name từ control bao quanh.

## 3.16. Image

**Mục đích:** Hiển thị ảnh màu hoặc SVG icon đơn sắc.

**Pattern/API:**

- `img(source)` hoặc `svg()`.
- `.size(...)`, `.w(...)`, `.h(...)`, `.object_fit(...)`.
- `.with_loading(...)`, `.with_fallback(...)`.

**Lưu ý:**

- Ảnh có ý nghĩa cần text/accessible description.
- Ảnh trang trí không cần narration.
- Gallery selectable phải giữ selection ở view state và dùng control thật với ID ổn định.

## 3.17. Kbd

**Mục đích:** Hiển thị keyboard shortcut theo platform.

**Pattern/API:**

- `Kbd::new(Keystroke)`.
- `Kbd::label(...)`.
- `.appearance(false)` để bỏ style.
- `binding_for_action`, `binding_for_action_in`, `format`.

**Lưu ý:** Kbd chỉ hiển thị shortcut; nó không xử lý input hoặc thay thế key binding.

## 3.18. Label

**Mục đích:** Text, caption, secondary text, highlight hoặc masking.

**Pattern/API:**

- `Label::new(text)`.
- `.secondary(...)`, `.masked(...)`, `.selectable(...)`, `.highlights(...)`.

**State:** Label không selectable mặc định; selectable cho phép chọn text khi không rỗng/masked.

**Accessibility:** Screen reader nhận label node có text và secondary text; label sibling cùng dòng nên có ID riêng khi cần phân biệt.

**Form/Settings:** Dùng cho label và secondary description; field label vẫn nên gắn semantic với control tương ứng.

## 3.19. Marker

**Mục đích:** Hàng trạng thái, timeline divider, unread marker hoặc notice.

**Pattern/API:**

- Variant `Plain`, `Separator`, `Border`.
- Alignment, loading, `MarkerIcon`, `MarkerContent`.
- Text-aware shimmer.

**State:** Loading có spinner/shimmer; icon supplied có thể ưu tiên hơn spinner.

**Accessibility:** Dùng text có nghĩa, stable ID và `Role::Status` cho progress update; không dựa màu/icon/animation đơn độc.

## 3.20. MessageScroller

**Mục đích:** Danh sách conversation virtualized, hỗ trợ row height thay đổi, tail-follow và prepend history.

**Pattern/API:**

- `MessageScrollerState` quản row count, alignment, scroll, splice và remeasure.
- `MessageScroller` cấu hình scrollbar, jump button và style.

**State:** App giữ messages, IDs, unread state; append/prepend/splice phải khớp source data.

**Accessibility:** Viewport được công bố như log; row phải có nội dung có nghĩa và ID ổn định.

## 3.21. Message

**Mục đích:** Primitive trình bày một conversation row.

**Pattern/API:**

- `Message` với alignment, ID/role, avatar, header/content/footer.
- `MessageGroup`, `MessageAvatar`, `MessageHeader`, `MessageContent`, `MessageFooter`.

**State:** Không tự quản sender, timestamp, delivery hoặc action; app cung cấp.

**Accessibility:** Có thể gắn stable ID và `Role::ListItem`; action phải có label.

## 3.22. Pagination

**Mục đích:** Điều hướng trang bằng page number và previous/next.

**Pattern/API:**

- `Pagination::new(id)`.
- Current page 1-based.
- Total pages, visible page count, compact, disabled, size.
- `on_click` nhận page.

**State:** Current page được clamp vào range; app giữ page state.

## 3.23. Progress

**Mục đích:** Progress bar ngang hoặc vòng tròn, determinate/indeterminate.

**Pattern/API:**

- `Progress::new(id)` hoặc `ProgressCircle::new(id)`.
- `.value(f32)`, `.loading(bool)`, `.color(...)`, sizing.
- Circle có custom size/content.

**State:** Value clamp 0–100; khi loading, value không còn ý nghĩa.

**Lưu ý:** Dùng progress khi có tiến độ định lượng; dùng spinner cho trạng thái đang chờ không xác định.

## 3.24. Questionnaire

**Mục đích:** Luồng câu hỏi tuần tự với answer, validation, progress và navigation.

**Pattern/API:** Compound API trên một `QuestionnaireState`, gồm question, choice, input, progress, error và navigation parts.

**State/interaction:** Single/multiple choice, freeform, sync validation, skip optional, reset, ordered submission snapshot; event answer/active/completion/submission.

**Accessibility:** Root dùng Form role; mỗi question là group; choice giữ radio/checkbox semantics; progress có position; error là alert; navigation là button.

## 3.25. Radio và RadioGroup

**Mục đích:** Lựa chọn loại trừ lẫn nhau.

**Pattern/API:**

- `Radio` có label, checked, disabled, size và custom content.
- `RadioGroup` có orientation, selected index, disable và `on_change`.
- Owner cập nhật state và notify.

**Keyboard:** Arrow di chuyển/chọn option enabled, wrap; Space chọn focused; disabled bị bỏ qua.

**Accessibility:** Group là một Tab stop; Tab vào checked hoặc option enabled đầu tiên; RTL đảo hướng.

**Form/Settings:** Phù hợp theme, output tab, JSON formatting hoặc language khi số option nhỏ và cần thấy cùng lúc.

## 3.26. Rating

**Mục đích:** Chọn hoặc hiển thị rating sao.

**Pattern/API:**

- `Rating::new(id)`.
- `.value(...)`, `.max(...)`, size, color, disabled, `.on_click(...)`.

**Keyboard:** Arrow thay đổi value; Home/End min/max; Enter/Space activate.

**Accessibility:** Một Tab stop; focus theo value; RTL đảo hướng; disabled không focus.

## 3.27. Skeleton

**Mục đích:** Placeholder loading giữ hình dạng layout.

**Pattern/API:** `Skeleton::new()` với sizing/shape; `.secondary()` cho biến thể dịu.

**State:** App quyết định lúc render skeleton hoặc content thật. Skeleton không thay thế loading state nghiệp vụ.

## 3.28. Slider

**Mục đích:** Chọn số trong range, single/range, orientation, step và mapping.

**Pattern/API:**

- `SliderState` với min/max/step/default/mapping.
- `Slider::new(&state)`.
- Event `Change` và `Release`.

**Keyboard:** Arrow ±1 step, PageUp/Down ±10, Home/End bounds; range thao tác thumb cuối; RTL đảo hướng ngang.

**Accessibility:** Tab stop, focus ring, `.accessibility_label(...)`, tab-order builders.

## 3.29. Spinner

**Mục đích:** Loading indicator động.

**Pattern/API:** `Spinner::new()` với icon/color/size; Loader hoặc LoaderCircle.

**Lưu ý:** Spinner chỉ biểu thị waiting state; dùng `Progress` khi có tiến độ định lượng.

## 3.30. Stepper

**Mục đích:** Chỉ tiến trình qua các bước tuần tự.

**Pattern/API:**

- `Stepper`/`StepperItem`.
- `.items(...)`.
- `.selected_index(...)` zero-based.
- Item icon/content/disabled.
- Orientation và size.
- `.on_click(...)` nhận step.

**Form:** Có thể dùng cho multi-step form; app giữ active step và validation.

## 3.31. Switch

**Mục đích:** Boolean on/off, đặc biệt phù hợp preference.

**Pattern/API:**

- `Switch::new(id)`.
- `.checked(bool)`.
- `.on_change(...)`.
- Label, accessible name, disabled, tooltip, size và tab settings.

**State:** Owner giữ state và gọi notify; toggle có animation; disabled không animate.

**Accessibility:** Visible label đặt tên; nếu không có label dùng `.accessibility_label(...)`.

**Form/Settings:** Phù hợp setting style, đặc biệt preference áp dụng ngay. Với staged Settings, phải nói rõ switch chỉ sửa draft.

## 3.32. Tag

**Mục đích:** Nhãn nhỏ cho category, status hoặc metadata.

**Pattern/API:** Semantic variants, custom color, outline, size, rounded và child.

**State:** Không có interaction built-in; filter click phải do app quản lý state/event.

**Lưu ý:** Tag không nên thay thế Button hoặc status control.

## 3.33. TextView

**Mục đích:** Markdown/simple HTML với selection, links, images, code block controls và plugin.

**Pattern/API:**

- `markdown(...)`.
- `TextView::markdown(...)` hoặc `.html(...)`.
- Line clamp, streamed fade và plugin.
- `TextViewState` cho highlight/reveal và text query.

**State/interaction:** Selectable mặc định; callback link/task list; copy/select-all menu qua Root.

**Lưu ý:** Raw text/document content cần xử lý privacy và escaping ở boundary trước khi render.

## 3.34. Toggle và ToggleGroup

**Mục đích:** Button-like on/off/selection cho toolbar hoặc filter. `Switch` phù hợp hơn cho settings-style control.

**Pattern/API:**

- `Toggle`/`ToggleGroup`.
- Label/icon/checked/disabled/style/size/on_click.
- Group callback trả `Vec<bool>`.

**State:** Controlled state nên ở parent. Single-selection group chọn item mới; click item đang chọn có thể bỏ chọn. Disabled bị bỏ qua.

**Keyboard:** Arrow/Home/End/Enter/Space; toolbar có thể dùng roving focus.

**Accessibility:** Group cần accessible label; icon-only toggle cần label hoặc tooltip.

## 3.35. Tooltip

**Mục đích:** Gợi ý text/rich content khi hover hoặc focus.

**Pattern/API:**

- `Tooltip::new(...)` hoặc `.element(...)`.
- `.action(...)`, `.key_binding(...)`.
- `.build(window, cx)`.
- Component hỗ trợ `.tooltip(...)`.

**State:** Delay mặc định hover khoảng 500ms và grace khoảng 300ms; Root cần cho GPUI-Kit-managed tooltip khi dùng API tương ứng.

**Accessibility:** Không đặt thông tin thiết yếu chỉ trong tooltip; mobile có thể tắt overlay. Action vẫn cần label hiển thị hoặc accessible.

---

# 4. Form Components

## 4.1. Input

**Mục đích:** Text field một dòng với validation, masking, prefix/suffix.

**Pattern/API:**

- Tạo `InputState` rồi render `Input::new(&state)`.
- Placeholder, default value, validation, mask, Escape-to-clear.
- Clear, size, disabled/readonly, context menu, paste hooks và token.
- `InputEvent` gồm change, focus transitions và Enter.

**State/interaction:**

- Có selection, clipboard, touch handles và suggestions.
- Readonly vẫn focus/select/copy được nhưng không sửa.
- Disabled/readonly không có suggestion.
- Up/Down chọn suggestion, Enter accept/emit press, Escape đóng popup, Shift+F10 mở context menu.

**Form/Settings:** Owner giữ domain value hoặc editor buffer rõ ràng; parse và domain validation ở boundary.

## 4.2. Textarea

**Mục đích:** Text nhiều dòng thông thường.

**Pattern/API:**

- `TextareaState::new(window, cx)`.
- `.rows`, `.auto_grow`, `.placeholder`.
- `Textarea::new(&state)`.
- State hỗ trợ read/write, insert/replace, cursor, wrap và search.

**State/interaction:** Overflow cuộn trong control; readonly vẫn focus/select/copy.

**Form/Settings:** Dùng cho description, prompt, notes hoặc text nhiều dòng; không dùng Input multiline nếu Textarea là semantic phù hợp.

## 4.3. Editor

**Mục đích:** Editor mã nhiều dòng có syntax highlight; khác `Input` và `Textarea`.

**Pattern/API:**

- `EditorState` rồi `Editor`.
- Language, line numbers, folding, tabs, initial value, font, gutter, scrollbar, search/decorations.
- LSP provider.

**State/interaction:** Multi-cursor, column selection, fold, search/replace, change event. Một số action phải được app bind.

**Accessibility:** `aria_label`, keyboard, hover bằng keyboard; readonly vẫn focus/select/copy/search.

## 4.4. Select

**Mục đích:** Chọn một item từ danh sách; hỗ trợ search, group, custom render, disabled và item height biến thiên.

**Pattern/API:**

- `SelectState` từ item implement `SelectItem`.
- `Select::new(&state)`.
- Placeholder, size, search, menu width, cleanability.
- Event `SelectEvent::Confirm`.

**Keyboard:** Up/Down, Enter/Space, Escape, Tab; letter keys cycle label hoặc mở search; disabled item bị bỏ qua.

**Accessibility:** Đặt accessible label ổn định; accessible value lấy từ title/prefix/placeholder chứ không suy ra từ custom visual text.

**Sizing caveat:** Nếu dùng `.variable_item_height(true)` để item dài được wrap, menu cần width tuyệt đối bằng `px`/`rem` để component đo chiều cao; relative `menu_width` không phù hợp cho phép đo variable-height. Đây là sizing của menu, không phải lý do để áp `flex_1()` tùy tiện lên `Select` trong parent row.

**Form/Settings:** Dùng cho model, language hoặc provider protocol khi danh sách dài hoặc có thể mở rộng.

## 4.5. Combobox

**Mục đích:** Dropdown searchable cho một hoặc nhiều giá trị.

**Pattern/API:**

- `ComboboxState` với `SearchableVec`.
- `.searchable(true)`, `.multiple(true)`, groups.
- `SearchableListItem` cho custom item.
- Custom trigger/footer/disabled item.

**State/interaction:** Set/add/remove/clear/read selection; event Change/Confirm; multi-select giữ menu mở.

**Keyboard:** Enter, Up/Down, Tab, Escape và click outside theo behavior component.

## 4.6. NumberInput

**Mục đích:** Numeric input có stepper, range, step và format.

**Pattern/API:**

- `NumberInput::new(&state)`.
- `InputState` cấu hình step, min/max, validation và number mask.
- Đọc formatted/unformatted value.

**State:** Ngoài range vẫn có thể edit rồi clamp khi blur; step tôn trọng bounds; PageUp/Down thay đổi ±10 bước.

**Accessibility:** Nếu label gần input không được liên kết rõ, đặt accessible label có nghĩa.

**Form/Settings:** Ưu tiên cho DPI, confidence threshold, quantity hoặc amount thay vì dựng stepper bằng nhiều Button. Validation phải rõ ở client và server/domain layer.

## 4.7. DatePicker

**Mục đích:** Chọn ngày đơn/range, format, disabled dates và presets.

**Pattern/API:**

- `DatePickerState::new(window, cx)` hoặc `.range(...)`.
- `DatePicker::new(&state)`.
- Format, placeholder, cleanable, disabled, number of months, presets, year range, timezone.
- Event `Change`.

**Interaction:** Chọn giờ có thể giữ lịch mở; confirm bằng chọn lại, double-click, Enter, Escape hoặc click outside tùy flow.

## 4.8. TimeField

**Mục đích:** Input segmented cho giờ/phút, optional seconds và AM/PM.

**Pattern/API:** `TimeFieldState::new(window, cx)`, `TimeField::new(&time)`, precision và hour cycle.

**Keyboard:** Up/Down step segment, Left/Right/Tab chuyển segment, nhập số, `a`/`p`, Backspace/Delete reset.

## 4.9. OtpInput

**Mục đích:** OTP/PIN số.

**Pattern/API:**

- `OtpState` cấu hình length, initial value, mask, programmatic value/focus.
- `OtpInput` group/disabled/size.
- `OtpEvent`: change, completion, focus, blur.

**State/interaction:** Chỉ digit, tự chuyển cell, giới hạn length, complete khi đủ.

**Form:** Completion có thể trigger verify; subscription phải được giữ trên view.

## 4.10. Speech

**Mục đích:** Dictation thử nghiệm, phụ thuộc platform/feature.

**Pattern/API:** `SpeechState`, `SpeechEvent`, `SpeechStatus`, `SpeechButton`, `SpeechWaveform`.

**State:** `Idle`, `Connecting`, `Recording`, `Stopping`; event Started, Partial, Final, Cancelled, Error.

**Form:** Partial chỉ là preview; Final mới được chèn vào field. App sở hữu vị trí text và language picker; component không tự chèn text vào Input.

## 4.11. ColorPicker

**Mục đích:** Chọn màu qua palette, highlights hoặc hex; hỗ trợ HSLA/RGB/HSL/alpha.

**Pattern/API:** `ColorPickerState`, `ColorPicker::new(&state)`, `ColorSelect`, sizing/anchor/labels/icons.

**State:** Event `ColorPickerEvent::Change(Option<Color>)`; alpha được giữ khi chọn màu.

**Form:** `ColorSelect` phù hợp field giống Input/Select; color phải đi qua theme/token policy khi là app setting.

## 4.12. Form

**Mục đích:** Layout cho typed fields và footer; không tự submit hoặc persistence.

**Pattern/API:**

- `Form`, `Field`, `field`, `v_form`, `h_form`.
- Columns, label layout, field span/column/visible/size/description/required/custom child.
- Footer có thể span toàn grid.

**State/interaction:** App sở hữu value, validation, submission và responsive column; submit callback gắn vào `Button`.

**Accessibility:** Form field nên có label, required, description và error.

**Form/Settings:** Có thể dùng cho Settings có nhiều field; section heading nên span toàn grid. Xác minh `.column(...)` hay `.columns(...)` trong version source trước khi implement.

---

# 5. Layout Components

## 5.1. DescriptionList

**Mục đích:** Trình bày dữ liệu nhãn–giá trị có cấu trúc.

**Pattern/API:** `DescriptionList::new()`, horizontal/vertical, item/child/children, `DescriptionItem`, value/span, separator, label width và size.

**Lưu ý:** Phù hợp read-only metadata/config summary; không thay thế Form field khi người dùng cần sửa.

## 5.2. Root View

**Mục đích:** Root view do Base sở hữu, host content, overlay, keyboard traversal và selection copying.

**Pattern/API:**

- Gọi `gpui_kit::init(cx)` trước.
- `gpui_kit::open_window` tự bọc Root.
- Overlay qua window methods, không tự mount Root riêng.

**Lưu ý:** View có dialog, sheet, notification hoặc tooltip phải render dưới Root chính của window.

## 5.3. Theme

**Mục đích:** Theme, color/gradient token và registry.

**Pattern/API:**

- `ActiveTheme` và `cx.theme()` trong App context.
- `ThemeRegistry` watch directory và apply theme config.

**Lưu ý:** Application UI dùng semantic token, không hard-code raw color; theme mutation phải sync/refresh theo API public của version đang dùng.

## 5.4. Dialog

**Mục đích:** Overlay cho content, confirmation, warning hoặc form ngắn.

**Pattern/API:**

- `window.open_dialog`.
- Declarative `Dialog::new(cx)` với trigger/content.
- Header/title/description/footer/content.
- Size, position, overlay, close và animation.

**State/interaction:**

- Escape mặc định đóng tùy cấu hình.
- Có thể lồng dialog; đóng dialog trên cùng.
- Builder có thể chạy lại nên phải idempotent.
- Tạo entity trước nếu dialog cần state lâu dài.

**Focus:** Initial focus vào shell; dùng guard nếu cần focus nội dung chỉ một lần mỗi lần mở.

**Form/Settings:** Dùng cho provider credential, edit form hoặc confirmation; không dùng dialog chỉ để tạo khoảng trống.

## 5.5. Notification

**Mục đích:** Toast tạm thời hoặc OS notification cho info/success/warning/error.

**Pattern/API:**

- `window.push_notification`.
- `Notification`, `NotificationType`.
- Type/title/message/content/action/click/ID/placement/delivery/timing.
- Remove/clear.

**State:** Mặc định top-right và auto-dismiss; có thể persistent hoặc gắn ID. Hover/focus pause timer; action có thể tắt auto-hide.

**Lưu ý:** Notification không nên chứa raw OCR, số tiền nhạy cảm hoặc secret.

## 5.6. Popover

**Mục đích:** Contextual floating content mở từ trigger.

**Pattern/API:**

- `Popover::new(id)`.
- Selectable trigger, child/content.
- Anchor/offset/arrow/boundary/mouse button/appearance.
- `open`, `on_open_change`, `default_open`.
- `DismissEvent`.

**Lưu ý:** Dùng Popover cho content theo context; dùng Menu cho command; dùng Dialog/Sheet cho workflow dài hơn.

## 5.7. Resizable

**Mục đích:** Panel ngang/dọc có divider kéo, size range và nested layout.

**Pattern/API:**

- `h_resizable`/`v_resizable`.
- `resizable_panel`.
- Size, range, fixed, group, visible.
- `ResizableState::sizes`, `.on_resize`, event `Resized`.

**State:** App có thể lưu panel sizes; khi restore phải clamp theo kích thước window hiện tại.

## 5.8. Scrollable

**Mục đích:** Scroll dọc/ngang với custom scrollbar và scroll tracking.

**Pattern/API:**

- `ScrollableElement` overflow scrollbar.
- `ScrollHandle`, `.track_scroll()`.
- `VirtualList` cho collection lớn.

**State/interaction:** Bounce dọc tùy chọn; reduced motion được tôn trọng.

**Lưu ý:** Mỗi vùng scroll có một owner; không tạo nested scroll ngoài chủ đích. Scroll owner cần bounded size; trong column layout, flexible child thường cần `.flex_1().min_h_0()`. `overflow_hidden()` chỉ cắt nội dung, không thay thế scroll. Xem [Layout contract](#layout-contract).

## 5.9. Sheet

**Mục đích:** Panel trượt từ cạnh, phù hợp navigation, form hoặc nội dung bổ trợ.

**Pattern/API:**

- `WindowExt::open_sheet`/`open_sheet_at`.
- Title/content/footer/size/placement/overlay/resize/style/close.
- `close_sheet`.

**State/interaction:** Overlay click đóng có thể cấu hình; có resize và programmatic close.

**Focus/accessibility:** Nên có nhiều cách đóng, gồm Escape và close button; Root render sheet.

**Form/Settings:** Phù hợp form bổ trợ hoặc settings trên panel hẹp; Apply/Cancel vẫn do app quản lý.

## 5.10. Sidebar

**Mục đích:** Navigation panel, collapse, nested item, header/footer.

**Pattern/API:**

- Sidebar/header/footer/group/menu/menu item/toggle.
- Width/side/collapsed/collapsible.
- Icon/active/children/click/badge/context menu.

**Keyboard:** Roving focus; Up/Down/Home/End; Enter/Space; Right/Left cho submenu; RTL đảo.

**Accessibility:** Một Tab stop cho menu rows; stable item ID giúp giữ focus/submenu.

**Layout:** Sidebar/rail cố định nên giữ `.flex_shrink_0()`; vùng nội dung kế bên dùng `.flex_1().min_w_0()`. Khi sidebar và content cùng nằm trong root, dùng `.items_stretch()` nếu cần hai vùng stretch theo cross axis. Xem [Layout contract](#layout-contract).

## 5.11. StatusBar

**Mục đích:** Thanh trạng thái ngang cho thông tin hoặc action.

**Pattern/API:** `StatusBar::new()`, `.left`, `.right`, `.child(...)`, `.children(...)`.

**Lưu ý:** StatusBar là layout container; button/tooltip và semantic state do app cung cấp.

## 5.12. Toolbar

**Mục đích:** Container ngang cho action và text ngắn.

**Pattern/API:**

- `Toolbar::new(...)`.
- `child/children` cho control.
- `content/contents` cho text, separator, spacer và custom element.
- Size lan xuống control.
- `ToolbarGroup` đặt accessible group name.

**Keyboard:** Roving focus; arrow theo orientation, Home/End; Tab vào/ra, không phải tab stop cho từng item trong toolbar.

**Lưu ý:** Tooltip cung cấp name cho icon-only button; toolbar không thay thế command menu khi action cần discoverability cao.

**Layout:** Toolbar thường nên dùng `flex_nowrap()` để giữ action cùng một hàng. Dùng `items_center()` cho control có cùng trục dọc; dùng `gap_*` ở toolbar/group thay vì thêm spacing rời rạc vào từng built-in control. Chỉ cho phép `flex_wrap()` khi thiết kế đã xác định behavior ở cửa sổ hẹp.

---

# 6. Advanced Components

## 6.1. Diff

Read-only viewer cho unified/Git diff, source, excerpt và merge conflict. App giữ `DiffState`, file/mode/folding/scroll/selection/conflict. Viewer có keyboard navigation, copy source, fold và conflict action; không tự apply diff.

## 6.2. Command

**Mục đích:** Searchable command palette, grouping và shortcut hints.

**Pattern/API:** `CommandState`, item/group/separator, custom header/footer/empty/height; item có label/icon/Action/keywords/disabled.

**Keyboard:** Up/Down, Enter, Escape; Escape xóa query trước rồi mới cancel.

**Accessibility:** Search cần `aria_label` hoặc placeholder accessible name.

**Form/Settings:** Có thể group command `Settings`, nhưng không thay thế Settings page hoặc form field.

## 6.3. List

Virtualized desktop list với search, sections, selection và load more.

- `List`, `ListState`, `ListDelegate`, `ListItem`.
- Delegate cung cấp data/render.
- Stable keys, single/multi-selection, disabled item, DnD, scroll-to-item, debounce/infinite loading.
- Keyboard arrows/Home/End, Shift range, Ctrl/⌘A, Escape, Enter.

Selection phải theo stable key/domain ID.

## 6.4. Menu

**Mục đích:** Context/right-click hoặc trigger popup menu.

**Pattern/API:** `PopupMenu`, `PopupMenuItem`, `ContextMenuExt`, `DropdownMenu`; item/separator/label/link/submenu/size/scroll/context.

**State:** Nội dung dựng khi mở; menu rỗng không hiện; menu đang mở không rebuild tùy tiện.

**Keyboard:** Arrow, Home/End, Enter/Space, Escape, Tab.

**Accessibility:** Dropdown cần `accessibility_label`; custom item cần label.

**Form/Settings:** Có thể dùng checkable item cho preference menu; menu không thay `Select` nếu field là lựa chọn giá trị.

## 6.5. DataTable

**Mục đích:** Table lớn với virtual scrolling, sort, selection, column resize/reorder và load more.

**Pattern/API:**

- `TableDelegate`, `TableState`, `DataTable`.
- `Column` định nghĩa width, sort, alignment, fixed, resize, reorder và select.

**State:** Selection theo row key ổn định; hỗ trợ row/column/cell/range selection.

**Keyboard:** Arrows, Home/End, PageUp/Down, Escape, Shift/Ctrl/⌘ selection, Ctrl/⌘C, Tab ra khỏi bảng.

**Accessibility:** Custom `render_td` không tự bảo đảm screen reader; delegate cần `cell_label`, có thể override `row_label`.

## 6.6. Dock

**Mục đích:** Workspace gồm tab groups, nested split và dock sides.

**Pattern/API:** `DockArea`, `DockSkin`, `BasePanel`/`Panel`, `panel_handle`, `DockLayout`, `DockAreaState` dump/restore và factory.

**State:** Add/remove/active/maximize/move panel; `DockEvent` và `LayoutChanged` để persistence.

## 6.7. GridLayout

**Mục đích:** Dashboard grid do user sắp xếp với move/resize/push/compact.

**Pattern/API:** `GridLayoutState`, rules, `GridArea`, `GridItem`; item IDs phải khớp; area zero-based, span/limits/locked; event Change để lưu.

**Keyboard:** Arrow move, Shift+arrow resize, Escape cancel.

**Accessibility:** Grid/group/item nên có label và focus ring.

## 6.8. Tabs

**Mục đích:** Chia nội dung thành tab sections.

**Pattern/API:**

- `TabBar` với children, selected index, `on_click`.
- `Tab` có label/icon/variant/prefix/suffix/disabled/selected.

**State:** App giữ selected index khi view stateful; bar-level handler được ưu tiên khi phù hợp.

**Keyboard:** Một Tab stop; arrows wrap, Home/End, Enter/Space activate; focus movement không đổi selection; disabled skip; RTL đảo.

**Lưu ý:** Close button trong tab cần stop propagation để không activate tab ngoài ý muốn.

## 6.9. Tree

**Mục đích:** Dữ liệu hierarchical expandable/collapsible với custom render và selection.

**Pattern/API:**

- `TreeState` giữ items/focus/scroll/selection.
- `TreeItem`, `TreeEntry`.
- Render closure trả `ListItem`.

**State:** Single/multiple selection, programmatic update/select, disabled; selection theo ID qua collapse.

**Keyboard:** Arrow expand/collapse/navigate, Home/End, Enter toggle, Shift+arrows, Ctrl/⌘A, Space custom action.

## 6.10. VirtualList

**Mục đích:** Render collection lớn hiệu quả, chỉ render item visible.

**Pattern/API:**

- `v_virtual_list`/`h_virtual_list`.
- Entity/list ID/item-size data/renderer.
- `VirtualListScrollHandle`.
- Scroll tới item/bottom/offset.

**State:** App giữ data và selection; renderer không tự tạo identity random.

## 6.11. Plot

Primitive low-level để dựng chart: scale, shape, layout, axis, bar/line/area/pie/arc/stack. Dùng khi component `Chart` không đủ abstraction; không dùng để dựng chart mới chỉ vì chưa đọc API `Chart`.

## 6.12. Settings

**Mục đích:** UI sắp xếp options thành page/group/item, có search và các built-in controls có semantic rõ ràng.

`Settings` là container cho navigation, grouping và search; nó không phải lý do để bỏ qua các component control chuẩn. Với mỗi setting, phải ưu tiên built-in field/control trước khi dùng custom renderer.

**Cấu trúc ưu tiên:**

```text
Settings
└── SettingPage
    └── SettingGroup
        └── SettingItem
            └── SettingField
                └── Built-in GPUI-Kit control
```

**Pattern/API:**

- `Settings` → `SettingPage` → `SettingGroup` → `SettingItem`.
- Dùng `SettingField` làm field wrapper ưu tiên cho label, description, validation và control placement.
- Đặt built-in component phù hợp vào `SettingField`:
  - `Input` cho text một dòng.
  - `Textarea` cho text nhiều dòng.
  - `NumberInput` cho số có range hoặc step.
  - `Checkbox` cho option độc lập.
  - `Switch` cho preference hoặc capability toggle.
  - `RadioGroup` cho nhóm lựa chọn nhỏ.
  - `Select` cho danh sách lựa chọn dài.
  - `Combobox` cho lựa chọn cần search hoặc multiple selection.
  - `DatePicker`/`TimeField` cho ngày và giờ.
- Page hỗ trợ section/icon/reset/default-open.
- `SettingsState` quản selected page/group, query, focus và reveal item.
- Search theo title/description/keywords.
- Callback đổi value do app cung cấp.

**Quy tắc custom renderer:**

1. Không dùng custom renderer chỉ vì muốn kiểm soát markup dễ hơn.
2. Chỉ dùng custom renderer khi không có built-in component nào biểu đạt đúng semantic, interaction hoặc layout cần thiết.
3. Custom renderer vẫn phải compose từ component GPUI-Kit có sẵn trước khi tạo markup riêng.
4. Nếu bắt buộc dùng custom renderer, phải ghi rõ lý do và vẫn giữ label, focus, keyboard, disabled, validation và accessibility behavior.
5. `custom renderer` là fallback cuối cùng, không phải lựa chọn ngang hàng với `SettingField` và built-in control.

**State và persistence:** Component Settings không tự đồng nghĩa với storage, auto-save hoặc committed domain state. App phải sở hữu persistence, validation, draft/commit semantics và error handling.

**Project convention:** Với settings hiện tại, `SettingsView` sở hữu `SettingsDraft` và baseline; `SettingsStore` sở hữu committed snapshot. Nếu dùng component `Settings`, cần giữ boundary này. `SettingField` và built-in control chỉ biểu diễn UI; chúng không thay thế source of truth của `SettingsDraft` hoặc `SettingsStore`.

## 6.13. AlertDialog

**Mục đích:** Modal cảnh báo/xác nhận dựa trên Dialog.

**Pattern/API:** Declarative trigger/content hoặc `WindowExt::open_alert_dialog`; `DialogAction`/`DialogClose`; `on_ok`/`on_cancel` có thể quyết định đóng bằng bool.

**State/interaction:** Overlay click thường không đóng mặc định; Escape có thể bật; initial focus ưu tiên safe action; Enter kích hoạt focused control.

**Lưu ý:** Dùng cho hậu quả không thể hoàn tác hoặc quyết định cần xác nhận; không dùng cho mọi action ít rủi ro.

## 6.14. Empty

**Mục đích:** Empty/no-result/first-use presentation.

**Pattern/API:** Header/content/direct children, `EmptyMedia`, title, description; child có thể là Button/Input.

**State:** Stateless; app sở hữu empty state, action, validation và loading.

**Lưu ý:** Empty state nên giải thích hành động tiếp theo; child controls giữ semantic behavior của chúng.

## 6.15. Focus Trap

**Mục đích:** Giữ keyboard focus trong modal/overlay.

**Pattern/API:** `focus_trap("id", &focus_handle)`.

**State/interaction:** Tab/Shift-Tab cycle; nested trap ưu tiên trap trong cùng.

**Lưu ý:** Dialog/Sheet đã có focus management theo API; không thêm trap thủ công nếu component đã cung cấp.

## 6.16. GroupBox

**Mục đích:** Gom nội dung liên quan, đặc biệt form controls/settings.

**Pattern/API:**

- `GroupBox::new()`.
- `.child(...)`, `.title(...)`, `.footer(...)`, `.id(...)`.
- `.fill()`/`.outline()`.

**Form/Settings:** Có thể dùng cho personal info, subscription options, theme hoặc font size. Tránh lồng GroupBox/Card quá sâu.

## 6.17. HoverCard

**Mục đích:** Rich contextual preview mở bằng hover, khác Popover mở bằng click.

**Pattern/API:** `HoverCard::new(id)`, trigger, child/lazy content, open/close delay, anchor, callback, appearance.

**State:** Mở khi hover trigger/content; mobile tap toggle; outside đóng; delay không áp dụng mobile.

**Accessibility:** Visual-only và không phù hợp keyboard navigation đầy đủ; dùng Popover nếu content cần keyboard accessibility.

## 6.18. Input Group

**Mục đích:** Gộp Input/Textarea với prefix, suffix hoặc addon.

**Pattern/API:** `.input(...)`, `.addon(...)`, inline/block placement, InputState/TextareaState.

**State:** Change event; `set_value` programmatic không emit Change; hỗ trợ disabled/readonly/invalid/size.

**Accessibility:** Input cần aria label; icon-only button cần accessible label; addon click nên focus input.

**Form/Settings:** Dùng cho URL prefix, currency suffix, password action hoặc validation frame; group buttons phải phản ánh disabled/readonly.

## 6.19. Shimmer

**Mục đích:** Highlight chuyển động trên text trong loading/generated content ngắn.

**Pattern/API:** `ShimmerStyle` với duration/color/spread/direction/loop; `ShimmerText`.

**State:** App quyết định khi nào thay shimmer bằng content thật.

**Accessibility:** Reduced motion làm text tĩnh; không dùng motion hoặc color là tín hiệu duy nhất; dùng Progress cho phần trăm.

## 6.20. Table

**Mục đích:** Table composable/stateless, ít quản lý dữ liệu hơn `DataTable`.

**Pattern/API:** Table sections/rows; `TableHead`/`TableCell`; width/alignment; stable ID cho row reorder.

**Giới hạn:** Không built-in sort, selection, resize, reorder, virtualization hoặc keyboard navigation như `DataTable`.

## 6.21. TitleBar

**Mục đích:** Title bar tùy chỉnh, platform-aware, có window controls và drag.

**Pattern/API:** `TitleBar::new()`, `.child(...)`; Linux-only close callback; title bar/window options.

**State/interaction:** MacOS/Windows/Linux có behavior khác nhau; phải giữ drag, double-click và window control behavior theo platform.

**Lưu ý:** TitleBar là window chrome; không đưa business form hoặc action không liên quan vào đây.

---

# 7. Component selection cho Form và Settings

## 7.1. Form field mapping

Trong `Form`, dùng field wrapper (`Field`/`Form` API) cho label, description, required và validation; đặt semantic control có sẵn làm child. Không xem custom renderer là lựa chọn mặc định.

| Field cần biểu đạt | Field wrapper | Control ưu tiên | Ghi chú |
|---|---|---|---|
| Text ngắn | `Field`/`Form` | `Input` | Giữ `InputState`; controlled value |
| Text dài | `Field`/`Form` | `Textarea` | Có scroll nội bộ và auto-grow tùy cấu hình |
| Số có range/step | `Field`/`Form` | `NumberInput` | Ưu tiên hơn stepper tự dựng bằng Button |
| Boolean độc lập | `Field`/`Form` | `Checkbox` | Phù hợp staged form option |
| Preference bật/tắt | `Field`/`Form` | `Switch` | Phù hợp settings-style toggle |
| Ít lựa chọn loại trừ | `Field`/`Form` | `RadioGroup` | Hiển thị toàn bộ option |
| Nhiều lựa chọn dài | `Field`/`Form` | `Select` | Menu có thể search tùy component |
| Searchable selection | `Field`/`Form` | `Combobox` | Single hoặc multiple |
| Ngày | `Field`/`Form` | `DatePicker` | Dùng timezone/range API rõ ràng |
| Giờ | `Field`/`Form` | `TimeField` | Segmented input |
| Submit/reset/cancel | Form footer | `Button` | Không dùng clickable `div` |
| Lỗi field | `Field`/`Form` | Built-in validation + error text | Lỗi gần control |

Nếu built-in control không đủ, custom renderer chỉ là fallback. Renderer đó vẫn phải nằm trong field wrapper và tái sử dụng component semantic có sẵn khi có thể.

## 7.2. Settings row mapping

Settings row mặc định là một horizontal flex container với text group là flexible child và semantic control là peer có geometry riêng. Không làm cho toàn bộ row hoặc built-in control grow chỉ để phân bố khoảng trống.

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
            .child(label)
            .child(description),
    )
    .child(control)
```

Nếu control là `Input` hoặc `Select` và specification yêu cầu nó chiếm phần còn lại, đặt sizing contract lên field/container phù hợp và kiểm tra trạng thái focus, validation, disabled cùng nội dung dài. Không mặc định áp `.flex_1()` lên mọi built-in control.

Pattern:

```text
SettingItem
└── SettingField
    ├── Label + description + validation
    └── Built-in semantic control
```

`SettingField` là wrapper ưu tiên. Built-in control bên trong được chọn theo semantic:

| Loại setting | Container/field | Control ưu tiên |
|---|---|---|
| Text field | `SettingItem` + `SettingField` | `Input` / `InputGroup` |
| Text nhiều dòng | `SettingItem` + `SettingField` | `Textarea` |
| Số có range/step | `SettingItem` + `SettingField` | `NumberInput` |
| Boolean độc lập | `SettingItem` + `SettingField` | `Checkbox` |
| Preference/capability toggle | `SettingItem` + `SettingField` | `Switch` |
| Ít lựa chọn loại trừ | `SettingItem` + `SettingField` | `RadioGroup` |
| Danh sách lựa chọn dài | `SettingItem` + `SettingField` | `Select` |
| Lựa chọn cần search | `SettingItem` + `SettingField` | `Combobox` |
| Ngày/giờ | `SettingItem` + `SettingField` | `DatePicker` / `TimeField` |
| Không có control phù hợp | `SettingItem` + `SettingField` | Custom renderer có lý do cụ thể |

Mapping cho Settings của ứng dụng:

- Theme 3 option: `SettingField` + `RadioGroup`.
- Model/language/provider protocol dài: `SettingField` + `Select`, hoặc `Combobox` nếu cần search.
- Auto-run OCR/enable provider: `SettingField` + `Switch` khi là preference/capability.
- Include bounding-box coordinates: `SettingField` + `Checkbox` nếu là staged export option.
- DPI/confidence threshold: `SettingField` + `NumberInput`.
- Output tab/JSON formatting: `SettingField` + `RadioGroup` nếu ít option.
- Provider credential: `SettingField` + trạng thái credential và dialog/input flow riêng; không đưa secret vào settings snapshot.

Không tạo Settings row thủ công bằng `div()` nếu `SettingField` đã đáp ứng label, description, validation và control placement. Nếu custom renderer cần thiết, renderer phải compose từ built-in semantic component trước khi tạo markup riêng.

## 7.3. Immediate và staged state

Component không tự quyết định persistence.

### Immediate

- Update committed state.
- Apply behavior ngay.
- Notify.
- Rollback hoặc báo lỗi nếu persistence thất bại.

### Staged

- Update `SettingsDraft`.
- Giữ committed snapshot không đổi.
- Dirty state enable Save.
- Validate khi Save.
- Lỗi giữ draft.
- Thành công commit snapshot và tăng revision.

Không trộn hai semantics mà không biểu đạt rõ trong UI.

---

# 8. Những component cần ưu tiên trong repository hiện tại

Dựa trên code hiện tại và workflow desktop OCR:

| Khu vực | Component nên ưu tiên |
|---|---|
| Settings field text | `Input`, `Input Group` |
| Settings numeric | `NumberInput` |
| Settings boolean | `Switch` hoặc `Checkbox` theo staged/immediate semantics |
| Settings enum nhỏ | `RadioGroup` |
| Settings enum dài | `Select`/`Combobox` |
| Provider credential | `Dialog`/`Sheet` + sensitive `Input` |
| History filter | `Input`, `Select`, `Tabs` hoặc filter controls |
| Document list dài | `VirtualList`/`List` |
| OCR result table | `DataTable`/`Table` tùy nhu cầu sort/selection/virtualization |
| Workspace split | `Resizable` |
| App navigation | `Sidebar` |
| App chrome | `TitleBar`, `Toolbar`, `StatusBar` |
| Error/status | `Alert`, `Notification`, `Progress`, `Spinner` |
| Empty document/history | `Empty` |
| Confirmation destructive | `AlertDialog` |

---

# 9. Checklist khi dùng component

## API và ownership

- [ ] Đã kiểm tra public API trong đúng version `gpui-kit`.
- [ ] Owner của state đã được xác định.
- [ ] Component là controlled khi có state nghiệp vụ.
- [ ] Callback cập nhật owner và gọi `cx.notify()` sau mutation.
- [ ] Subscription/task được giữ trên owner.
- [ ] ID ổn định theo domain identity.

## Semantic component

- [ ] Đã tìm component có sẵn trước khi dùng custom markup.
- [ ] Không dùng `div().on_click(...)` thay control chuẩn.
- [ ] Đã chọn đúng giữa `Checkbox`, `Switch`, `Toggle`, `RadioGroup`, `Select` và `Combobox`.
- [ ] Input có label/placeholder/accessible name phù hợp.
- [ ] Icon-only control có accessible label.

## Layout và behavior

- [ ] Đã xác định main axis và cross axis của từng flex container.
- [ ] `justify_*` đang điều khiển main axis và `items_*` đang điều khiển cross axis.
- [ ] Flexible child có `min_w_0()`/`min_h_0()` phù hợp.
- [ ] Fixed rail, icon group hoặc action group có `flex_shrink_0()` khi cần giữ geometry.
- [ ] Không áp `flex_1()`/`flex_grow_*()`/`flex_shrink_*()` lên built-in control nếu không có sizing contract rõ ràng.
- [ ] `gap_*` đặt ở parent; không dùng offset rời rạc để sửa hierarchy layout.
- [ ] `flex_wrap()` chỉ dùng khi control row được thiết kế cho việc xuống dòng; nếu không dùng `flex_nowrap()`.
- [ ] Scroll owner có bounded size và mỗi vùng chỉ có một owner.
- [ ] `overflow_hidden()` chỉ dùng để clip/boundary, không xem là cơ chế scroll.
- [ ] Không tạo nested scroll ngoài chủ đích.
- [ ] Overlay có focus/dismissal behavior phù hợp.
- [ ] Các state rest/hover/focus/selected/disabled/loading/error được xử lý.
- [ ] Collection lớn có virtualization.

## Form/Settings

- [ ] Field có label, description và validation gần control.
- [ ] Đã xác định immediate hay staged semantics.
- [ ] Save không submit lặp.
- [ ] Save lỗi giữ draft.
- [ ] Reset có baseline rõ ràng.
- [ ] Credential không lọt vào snapshot, event, log hoặc UI text.

## Test

- [ ] Pure logic có `#[test]`.
- [ ] Entity/action/subscription/async có GPUI test khi cần.
- [ ] Production view được render trong UI test.
- [ ] Render frame trước query và sau state/focus/resize change.
- [ ] Query dùng stable ID và scope khi cần.
- [ ] Disabled behavior được kiểm tra bằng interaction thật.
- [ ] Focus/keyboard/accessibility được kiểm tra cho control tương tác.
- [ ] Empty/loading/error/cancelled state được bao phủ.
