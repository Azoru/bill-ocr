# Breadcrumb trong GPUI Kit

> Tên đúng là **Breadcrumb**. “Breadcum” trong yêu cầu là lỗi chính tả.
>
> Báo cáo này nghiên cứu `gpui-kit`/`gpui-component` phiên bản `1.1.0` và chỉ mô tả thiết kế, API cùng cách sử dụng. Chưa có component riêng nào được thêm vào `crates/view`.

## 1. Breadcrumb là gì?

Breadcrumb là một dải điều hướng phân cấp, cho biết vị trí hiện tại của người dùng trong cấu trúc ứng dụng. Ví dụ:

```text
Hoá đơn > Tháng 12 > Chi tiết
```

Một Breadcrumb gồm:

- **Container:** hàng ngang chứa toàn bộ các mục.
- **Item:** nhãn của từng cấp trong đường dẫn; các cấp trước thường có thể click để quay lại.
- **Separator:** dấu phân cách trực quan giữa hai item, trong GPUI Kit là icon chevron.
- **Item hiện tại:** thường là item cuối, được hiển thị nổi bật hơn và thường không nên điều hướng.

Breadcrumb không tự quản lý route hay navigation state. Ứng dụng phải cung cấp callback cho từng item có thể click.

## 2. Component có sẵn trong GPUI Kit 1.1.0

GPUI Kit expose component library thông qua facade:

```rust
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
```

Các đường dẫn đã xác minh:

- Dependency workspace: `Cargo.toml:24` — `gpui-kit = "1.1.0"`.
- Re-export component library: `gpui-kit-1.1.0/src/lib.rs:171-200`.
- Module public: `gpui-component-1.1.0/src/lib.rs:50` — `pub mod breadcrumb`.
- Implementation: `gpui-component-1.1.0/src/breadcrumb.rs`.

Không cần import trực tiếp `gpui-component`; crate thành viên nên dùng dependency trực tiếp `gpui-kit` đã khai báo trong `crates/view/Cargo.toml`.

## 3. API public

### 3.1 `Breadcrumb`

```rust
pub struct Breadcrumb { /* fields nội bộ */ }
```

#### `Breadcrumb::new`

```rust
pub fn new() -> Self
```

Tạo một Breadcrumb mới. ID mặc định được lấy từ vị trí gọi `new()` bằng `#[track_caller]`.

#### `Breadcrumb::id`

```rust
pub fn id(self, id: impl Into<ElementId>) -> Self
```

Gán ID tường minh cho container. Cần dùng khi nhiều Breadcrumb được tạo từ cùng một call site, chẳng hạn trong vòng lặp; nếu không, các instance có thể dùng chung ID mặc định.

#### `Breadcrumb::child`

```rust
pub fn child(self, item: impl Into<BreadcrumbItem>) -> Self
```

Thêm một item. `&'static str`, `String` và `SharedString` có thể tự chuyển thành `BreadcrumbItem` nhờ các implementation `From` có sẵn.

#### `Breadcrumb::children`

```rust
pub fn children(
    self,
    items: impl IntoIterator<Item = impl Into<BreadcrumbItem>>,
) -> Self
```

Thêm nhiều item từ một iterator.

### 3.2 `BreadcrumbItem`

```rust
pub struct BreadcrumbItem { /* fields nội bộ */ }
```

#### `BreadcrumbItem::new`

```rust
pub fn new(label: impl Into<SharedString>) -> Self
```

Tạo item với nhãn hiển thị. Nhãn được lưu dưới dạng `SharedString`, phù hợp với các chuỗi dùng trong element GPUI.

#### `BreadcrumbItem::disabled`

```rust
pub fn disabled(self, disabled: bool) -> Self
```

Đặt item vào trạng thái vô hiệu hóa.

#### `BreadcrumbItem::on_click`

```rust
pub fn on_click(
    self,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
) -> Self
```

Gắn callback xử lý click. Callback nhận event click, window và application context của GPUI.

Item có callback và không bị disabled được xem là link tương tác. Item disabled không chạy callback.

### 3.3 Style

`Breadcrumb` và `BreadcrumbItem` đều implement `Styled`, nên có thể áp dụng các phương thức style GPUI thông qua fluent API. Tuy nhiên, các field nội bộ như `items`, `label`, `on_click`, `is_last` và ID riêng của item không phải API public.

## 4. Cấu trúc render và mapping sang GPUI Kit

Implementation hiện tại ánh xạ như sau:

| Khái niệm | Cài đặt trong GPUI Kit |
|---|---|
| Container | `Breadcrumb` implement `RenderOnce` |
| Hàng ngang | `h_flex()` và `.flex_row_dir(cx)` |
| Khoảng cách | `.gap_1p5()` |
| Cỡ chữ | `.text_sm()` |
| Màu mặc định | `.text_color(cx.theme().muted_foreground)` |
| Item cuối | Đổi sang `cx.theme().foreground` |
| Separator | `Icon` với `IconName::ChevronRight` hoặc `ChevronLeft` |
| RTL | Dùng `LayoutDirection::global(cx).is_rtl()` để đảo chevron |
| Item có thể click | `Role::Link`, `.cursor_pointer()`, `.on_click(...)` |
| Item không click | `Role::ListItem` |
| Disabled item | `.a11y_disabled(true)` và không gắn handler |
| Landmark | Container có `Role::Navigation` |

Import path khuyến nghị khi dùng trong `crates/view`:

```rust
use gpui_kit::component::breadcrumb::{Breadcrumb, BreadcrumbItem};
use gpui_kit::*;
```

Ví dụ tối giản:

```rust
Breadcrumb::new()
    .child("Hoá đơn")
    .child("Tháng 12")
    .child("Chi tiết")
```

Ví dụ có item điều hướng:

```rust
Breadcrumb::new()
    .child(
        BreadcrumbItem::new("Hoá đơn")
            .on_click(|_, _window, _cx| {
                // Gọi luồng điều hướng của ứng dụng tại đây.
            }),
    )
    .child(BreadcrumbItem::new("Tháng 12"))
    .child(BreadcrumbItem::new("Chi tiết"))
```

Callback trong ví dụ chỉ minh họa chữ ký API. Ứng dụng hiện chưa có navigation state hoặc route abstraction trong phần `crates/view` đã khảo sát, vì vậy không nên tự thêm state vào một wrapper chỉ để làm Breadcrumb.

## 5. Hành vi chi tiết

### Item cuối

Implementation đánh dấu item cuối nội bộ bằng `is_last` để đổi màu sang foreground. API hiện tại không tự cấm click item cuối: item cuối vẫn có thể có `on_click`.

Về UX, nên thống nhất quy ước ở cấp ứng dụng: item cuối thường là vị trí hiện tại nên không gắn callback, trừ khi sản phẩm có chủ đích khác.

### Item disabled

Khi `disabled(true)`:

- Item không gắn click handler.
- Callback không được gọi.
- Item vẫn render label.
- Accessibility node được đánh dấu disabled.
- Màu dùng muted foreground.

`disabled` có ưu tiên hơn `on_click` về hành vi tương tác.

### Separator

Separator chỉ là icon trang trí giữa các item:

- Không phải item điều hướng.
- Không nhận click.
- Dùng chevron phải trong LTR.
- Dùng chevron trái trong RTL.

### Danh sách rỗng và danh sách một item

- `Breadcrumb::new()` không có item vẫn render một navigation container rỗng.
- Một item render không có separator.
- Từ hai item trở lên, separator được chèn giữa mỗi cặp item.

Nếu ứng dụng không muốn hiển thị landmark rỗng, cần quyết định ở cấp gọi component; implementation gốc không tự ẩn container.

### Nhãn dài và overflow

Implementation gốc không thể hiện cơ chế truncation, ellipsis, wrapping hoặc overflow riêng cho label. Khi đặt Breadcrumb vào title bar hoặc vùng hẹp, cần kiểm tra layout thực tế và quyết định chính sách overflow của ứng dụng.

### ID

- ID của container mặc định lấy từ call site của `Breadcrumb::new()`.
- Khi nhiều Breadcrumb tạo từ một call site, cần dùng `.id(...)` với ID ổn định và khác nhau.
- ID của các `BreadcrumbItem` được implementation gán theo index lúc render. Đây là ID kỹ thuật của element, không phải identity nghiệp vụ; không nên dùng nó để biểu diễn ID document, invoice hoặc route.

## 6. Accessibility

Implementation có các semantics sau:

- Container có `Role::Navigation`, nên được expose như navigation landmark.
- Item có label accessibility lấy từ label hiển thị.
- Item có callback và không disabled có `Role::Link`.
- Item không có callback có `Role::ListItem`.
- Item disabled được đánh dấu disabled.

Source component có test cho các hành vi:

- Breadcrumb là navigation landmark.
- Disabled item expose disabled state.
- Item expose label.
- Hai Breadcrumb sibling giữ được hai landmark riêng.

### Giới hạn accessibility cần lưu ý

Implementation hiện tại không tự cung cấp:

- `aria-label`/tên riêng cho navigation landmark.
- `aria-current` cho item hiện tại.
- Semantics route hoặc trạng thái selected.

Nếu màn hình có nhiều navigation landmark, hoặc cần thông báo rõ item hiện tại cho screen reader, cần xác định cách bổ sung semantics trước khi xây wrapper. Không nên giả định Breadcrumb gốc đã xử lý các yêu cầu này.

## 7. Có cần wrapper riêng trong `crates/view` không?

Khuyến nghị ban đầu là **không sao chép lại layout hoặc separator**. GPUI Kit đã có Breadcrumb public và component này bao phủ phần render cơ bản.

Nếu ứng dụng cần một wrapper, wrapper nên mỏng và tập trung vào quy ước nghiệp vụ:

```rust
pub struct NavigationCrumb {
    pub id: String,
    pub label: String,
    // Thông tin điều hướng của ứng dụng, nếu có.
}
```

API wrapper nên:

1. Nhận danh sách item có ID nghiệp vụ ổn định.
2. Chuyển label sang `BreadcrumbItem::new(...)`.
3. Gắn callback điều hướng cho các item phù hợp.
4. Nhận/gán ID ổn định cho chính Breadcrumb khi render lặp lại.
5. Chốt rõ quy ước item cuối có click hay không.
6. Không giữ bản sao navigation state nếu state đã thuộc về app shell hoặc feature view.

Không nên đưa `index` làm ID nghiệp vụ. Khi danh sách thay đổi thứ tự, index không còn đại diện cho cùng một item.

Một wrapper nên được cân nhắc khi có ít nhất một nhu cầu rõ ràng mà API gốc chưa giải quyết, chẳng hạn:

- Chuẩn hóa ID/route của ứng dụng.
- Chuẩn hóa việc item cuối không clickable.
- Bổ sung semantics cho current item hoặc landmark name.
- Chuẩn hóa overflow riêng cho title bar.

Nếu chưa có navigation model trong `crates/view`, dùng trực tiếp `gpui_kit::component::breadcrumb::Breadcrumb` sẽ đơn giản và ít rủi ro hơn.

## 8. Test đề xuất

Khi tích hợp hoặc viết wrapper, nên test theo hành vi public:

### Unit/logic

- Danh sách rỗng.
- Một item không tạo separator.
- Nhiều item tạo đúng số separator.
- Item disabled không kích hoạt callback.
- Item có callback kích hoạt đúng callback.
- Item cuối tuân theo quy ước đã chọn.
- Label Unicode và tiếng Việt được giữ nguyên.
- ID ổn định khi danh sách được sắp xếp lại.

### Headless UI với GPUI Kit

Dùng `#[gpui_kit::test]` và window headless khi cần kiểm tra:

- Render Breadcrumb thật.
- Query element theo ID ổn định.
- Click item và kiểm tra state/navigation callback.
- Kiểm tra disabled item không đổi state.
- Kiểm tra accessibility role của container và item.
- Kiểm tra layout/overflow nếu Breadcrumb nằm trong title bar hẹp.

Không gọi OCR engine hoặc dịch vụ ngoài trong các test này. Callback nên cập nhật state kiểm soát được trong test.

## 9. Kết luận

GPUI Kit 1.1.0 đã có component `Breadcrumb` public, đủ cho use case điều hướng phân cấp cơ bản. Cách dùng khuyến nghị là import trực tiếp:

```rust
use gpui_kit::component::breadcrumb::Breadcrumb;
```

Chỉ nên tạo wrapper trong `crates/view` khi ứng dụng cần gắn Breadcrumb với navigation model, ID nghiệp vụ, quy ước item cuối, semantics accessibility bổ sung hoặc chính sách overflow. Không nên tự triển khai lại separator/layout đã có trong GPUI Kit.
