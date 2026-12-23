# Thiết kế ứng dụng bill-ocr

Tài liệu **full product**. Chỉ ghi những gì đã được chỉ định. Thành phần UI lấy từ [GPUI Kit components](https://gpui-kit.com/component/). Mục **Chưa chỉ định** không được tự điền khi triển khai.

Nguồn: câu trả lời thiết kế (2026-12-15). Quy tắc code: `CLAUDE.md`.

---

## 1. Sản phẩm

| Hạng mục | Chỉ định |
| --- | --- |
| Việc làm | OCR ảnh (hóa đơn, bản biểu) thành file Excel |
| Người dùng | Người dùng phổ thông, kế toán, chủ doanh nghiệp |
| Bill | Mọi loại đã nêu: hóa đơn, bản biểu |
| Ảnh đầu vào | `jpeg`, `jpg`, `png`, `HEIC` (iPhone) |
| OCR | Cloud, OpenAI-compatible API |
| Kết quả OCR | Tập trung vào **bảng biểu**; trên màn OCR preview **sửa được** |
| Lưu trữ | Local, SQLite. Chưa thiết kế hệ thống cloud dữ liệu; **chừa chỗ** cho kế hoạch sau |
| Nền tảng | Windows và macOS. **Hiện tập trung Windows** |
| Ngôn ngữ UI | Tiếng Việt. Có hỗ trợ i18n **sau này** |
| Ghi chú | Từng bill/ảnh; **GPUI Kit Editor** + decorations; **tối đa 1000 ký tự**; Text (không Markdown); lệnh §4.1; màn **lịch sử không hiện** |

Không có: chat (`Message`, `Bubble`, `MessageScroller`, `Marker`), dashboard (`Chart`, `GridLayout`). Ghi chú không phải luồng chat.

---

## 2. Cửa sổ

- **Một cửa sổ duy nhất.** Không mở cửa sổ thứ hai (kể cả Settings).
- **TitleBar** tùy biến, hướng hiện đại.
- Cửa sổ **bo tròn**.
- **Root** ở lớp ngoài cùng của cửa sổ (theme, dialog, notification, overlay).
- **Không dùng Dock** (tab/split).
- **Không dùng Toolbar.**
- Có: **Sidebar**, **Tabs**, **Resizable**, **StatusBar** (floating đáy khung nội dung), **Menu** (menu bar), **Command** (command palette).
- Ưu tiên bố cục: **tập trung preview kết quả**.

### Vùng cửa sổ (thành phần)

```text
┌─────────────────────────────────────────────────┐
│ TitleBar                                        │
├──────────┬──────────────────────────────────────┤
│          │  nội dung màn hiện tại               │
│ Sidebar  │  (OCR | lịch sử | settings)          │
│          │  Resizable giữa các panel            │
│          │  Tabs (nơi có tab)                   │
│          │                                      │
│ [⚙]      │           StatusBar (floating)       │
└──────────┴──────────────────────────────────────┘
```

- Nút Settings: **icon bánh răng**, **dưới cùng bên trái của Sidebar**. Bấm → **full-page settings** thay nội dung trang, không cửa sổ mới.
- **StatusBar**: **floating** sát **đáy khung nội dung** (cột phải), **không** chiếm một vùng full-width riêng dưới cửa sổ.

Command palette: **hướng tìm kiếm**.

---

## 3. Ba màn hình

Màn mặc định lúc mở: **OCR**.

| Màn | Việc | Xuất Excel |
| --- | --- | --- |
| OCR | Ảnh input + preview kết quả (sửa được) | Có, tính năng trong trang |
| Lịch sử OCR | Session (nhiều bill / session) | Có, tính năng trong trang |
| Full-page settings | Cài đặt | Không (không được chỉ định) |

Chuyển màn không tạo cửa sổ mới.

---

## 4. Màn OCR (chính)

### Mở ảnh

Cả ba cách:

- Kéo-thả
- **Attachment**
- Dialog hệ thống

Định dạng nhận: jpeg, jpg, png, HEIC.

### Session và nhiều bill

- Đơn vị danh sách / lịch sử: **session**, không phải từng bill lẻ.
- Một session chứa **nhiều bill**.
- Nhiều bill trong session: **Carousel**.
- Carousel màn OCR phải giữ đúng mẫu bố cục đã xác minh: một hàng `h_flex` `w_full`/`items_center`/`gap_4` với ba slot `flex_1` bằng nhau; slot trước căn phải, slot nội dung chứa Carousel, slot sau căn trái. Chỉ một sai lệch nhỏ cũng có thể làm căn chỉnh UI sai hoàn toàn.

### Luồng OCR

- Có **Stepper**.
- Trong lúc chạy: **Shimmer**.
- **Cho phép hủy job.**

### Preview

- Ưu tiên hiển thị **preview kết quả**.
- Kết quả là **bảng biểu**, **edit được**.
- Ảnh input hiển thị cùng trang OCR.
- Mỗi bill/ảnh **có ghi chú**, soạn bằng **một GPUI Kit Editor** (xem §4.1). Không còn vùng nhập Markdown thô và không còn preview `TextView`.

### 4.1 Ghi chú — Editor + decorations

- Một **Editor** catalog. Chrome mặc định **tắt** (số dòng, folding, syntax highlighting; gutter/overview ruler tắt trong phạm vi API cho phép).
- Nội dung: **Text** + **decorations**. Không lưu/preview Markdown. Schema lưu file/DB: **chưa chỉ định**; UI/mock giữ Text và decorations **trên bill in-memory**.
- **Tối đa 1000 ký tự.** Không nhận thêm khi đã đủ 1000. Hiện **Label** `n/1000`.
- Chỉ trên **màn OCR**. Lịch sử không hiện note.

**Lệnh định dạng đã chọn** (không thêm lệnh khác). Trích dẫn, việc cần làm, đường kẻ: **không dùng**.

| Lệnh | Hành vi |
| --- | --- |
| Đậm, nghiêng, gạch ngang | Text style theo **range** đã bôi; **toggle theo state toolbar** (on→subtract cả selection, off→union cả selection, kể cả khe plain). Không bôi: style dính cho **ký tự gõ sau đó**. Interval cùng cờ **rời, không kề, O(n)** — chi tiết `docs/rte-inline.md`. |
| Hyperlink | Tạm thời toggle text style theo range giống đậm/nghiêng. Không bôi: **không làm gì**. |
| Tiêu đề H1–H6 | Text style **cả dòng**; một dòng một cấp; bấm cấp khác **đổi cấp**. Cỡ chữ theo tỉ lệ Markdown `TextView`: H1 1.8×, H2 4/3×, H3 17/15×, H4 1×, H5 14/15×, H6 13/15× body. Cơ chế API: chọn trong Editor/GPUI Kit. Nút mặc định **H1**. |
| Danh sách dấu đầu dòng | Cả dòng; **toggle**; prefix **decoration/icon** `•` (không chèn text). |
| Danh sách đánh số | Cả dòng; **toggle**; prefix decoration `1.` `2.` `3.` theo **khối dòng list số liên tiếp**. |
| Thụt list | Cả dòng; **toggle**; prefix decoration dạng tab (không chèn text). |
| Xóa định dạng | Gỡ **mọi decoration** trên range, gồm prefix list; về plain text. |

Không dùng: mã nội dòng, khối mã, gạch chân, căn lề, ảnh, bảng, embed.

| Vai trò trong view | Component |
| --- | --- |
| Vùng soạn | **Editor** |
| Nút lệnh | **IconButton** / **Toggle**, **Icon**, **Tooltip** |
| Nhóm heading | **DropdownButton**, **Menu** |
| Đếm ký tự `n/1000` | **Label** |

Thành phần catalog phù hợp đã chọn / đã nêu: **Carousel**, **Image**, **Scrollable**, **Shimmer**, **Stepper**, **Attachment**, **Resizable** (tách ảnh / preview nếu tách panel). Bảng edit: catalog có **Table** / **DataTable** — **cột, schema, cách edit ô: chưa chỉ định**.

### Xuất

Xuất Excel từ trang OCR. Nút/vị trí cụ thể trên trang: chưa chỉ định.

---

## 5. Màn lịch sử OCR

- Danh sách theo **session**.
- Mỗi session: nhiều bill.
- **Filter**, **sort**, **tìm theo tên**.
- Ba layout (chọn được): **list**, **details**, **large icon**.
- Bấm một mục: hiện **kết quả OCR đã chốt cuối cùng**.
- Xuất Excel từ trang lịch sử như trang OCR.
- **Không hiện ghi chú** trên màn lịch sử.

Thành phần catalog: **List** / **VirtualList** (list), **Table** / **DataTable** (details dạng cột), **Image** + **Label** (large icon). **Carousel** khi session nhiều bill.

**Tiêu chí filter/sort ngoài tìm theo tên: chưa chỉ định.**

---

## 6. Settings (full-page)

- Không cửa sổ mới.
- Nút bánh răng, **dưới cùng bên trái của Sidebar**.
- Trong settings người dùng chọn **mật độ**: compact và thoáng; **mặc định thoáng**.
- Theme: sáng, tối, **auto theo system**.
- Một controller sống suốt vòng đời app quản lý snapshot **đã áp dụng** và một **bản nháp chung** cho tất cả trang. Chuyển trang không reset bản nháp; sửa field chưa đổi theme, mật độ hoặc cấu hình đang áp dụng.
- Một nút **Apply** chung validate toàn bộ bản nháp, lưu thành công rồi mới publish snapshot mới. Khi đang tải/lưu, khóa field và Apply; Apply không có thay đổi không ghi lại dữ liệu. Lỗi lưu giữ snapshot cũ và bản nháp để thử lại.
- Trang **OCR**: DeepInfra; OpenRouter hiển thị nhưng disabled. Các field: model hỗ trợ, API key được che, concurrency và requests/phút là số nguyên dương. Chưa nối API OCR thật hoặc runtime `OcrService`; preview/mock và timer mô phỏng không đổi.
- Theme, mật độ và các tùy chọn OCR không nhạy cảm lưu trong `settings.json` version 1 ở thư mục cấu hình của OS, chỉ ghi khi Apply. Ghi file tạm cùng thư mục, flush/sync rồi replace, không xóa file đích trước.
- API key lưu trong **macOS Keychain / Windows Credential Manager**; JSON chỉ chứa credential reference, không chứa key. Không nạp key cũ vào textbox; để trống nghĩa giữ key hiện tại. Thay key dùng reference mới, commit file rồi dọn key cũ; lỗi cleanup sau commit là warning. Không có fallback plaintext hoặc bảo đảm transaction nguyên khối giữa file và credential store.
- Startup load chạy nền một lần. Defaults tạm trong lúc loading không được ghi đè cấu hình hỏng: file lỗi/khác version khóa Apply và báo lỗi. Credential thiếu/khóa vẫn cho đọc và lưu tùy chọn không thay key, với trạng thái missing/unavailable rõ ràng.
- Migration: chỉ đọc `ocr.json` version 1 khi chưa có `settings.json`, ghép appearance defaults và giữ credential reference. Chỉ ghi schema mới khi Apply; không xóa file cũ. File mới hỏng không fallback âm thầm sang file cũ.

**Đường dẫn, SQLite, i18n và các mục settings khác: chưa chỉ định.** Không suy ra thêm form field.

**Form** (component): không dùng cho luồng đã mô tả; không gắn Form vào OCR/lịch sử khi chưa có field list.

---

## 7. Phản hồi, tìm kiếm, nền

| Tình huống | Thành phần |
| --- | --- |
| Lỗi / thành công, cửa sổ **đang focus** | **Alert**, tự tắt theo timeout |
| Lỗi / thành công, cửa sổ **background** | **Notification** |
| Command palette | **Command**, hướng tìm kiếm |
| Theme | **Theme**: sáng, tối, auto (system) |
| Mật độ | Compact / thoáng (mặc định thoáng), chọn trong Settings |
| Zoom theo font | **Không hỗ trợ** |

Timeout Alert: **số giây chưa chỉ định**.

---

## 8. Map GPUI Kit (dùng / không dùng)

### Dùng (đã chỉ định hoặc bắt buộc bởi chỉ định trên)

| Component | Chỗ |
| --- | --- |
| Root | Lớp cửa sổ |
| TitleBar | Thanh tiêu đề tùy biến |
| Sidebar | Cột trái |
| Tabs | Tab trong cửa sổ (không Dock) |
| Resizable | Chia panel, ưu tiên preview |
| StatusBar | Floating sát đáy khung nội dung; không vùng full-width riêng |
| Menu | Menu bar |
| Command | Palette tìm kiếm |
| Settings | Trang cài đặt full-page |
| Button + Icon | Lệnh; bánh răng Settings (đáy trái Sidebar) |
| Attachment | Mở file |
| Image | Ảnh bill / large icon |
| Carousel | Nhiều bill trong session |
| Scrollable | Vùng cuộn panel |
| Shimmer | Đang OCR |
| Stepper | Màn OCR |
| Alert | Focus + timeout |
| Notification | Background |
| Theme | Sáng / tối / auto |
| List, VirtualList | Layout list lịch sử |
| Table, DataTable | Bảng kết quả / layout details |
| Label | Nhãn |
| Input | Tìm theo tên (lịch sử, palette) |
| Button, Icon, Toggle, Tooltip, DropdownButton, Menu, IconButton | Chrome ghi chú |
| Label | Đếm ký tự ghi chú `n/1000` |
| Editor | Vùng soạn ghi chú (Text + decorations; chrome catalog tắt) |

### Không dùng (đã loại hoặc ngoài phạm vi đã nói)

| Component | Lý do |
| --- | --- |
| Dock | Loại trừ |
| Toolbar | Loại trừ |
| Message, Bubble, MessageScroller, Marker | Không chat |
| Chart, Plot, GridLayout | Không dashboard |
| Form | Chưa có chỗ dùng được chỉ định |
| Questionnaire | Không |
| Rating, OtpInput, ColorPicker, Speech, Diff, Calendar (trừ nếu DatePicker được chỉ định sau) | Không được nêu |

Còn lại trên catalog: **chỉ thêm khi có chỉ định mới**.

---

## 9. Dữ liệu (ràng buộc, không schema bịa)

- Lưu **local SQLite**.
- Chừa hướng cloud dữ liệu sau; **không thiết kế** cloud đó trong tài liệu này.
- OCR **không** chạy local; gọi **OpenAI-compatible API**.
- Kết quả chốt của session/bill dùng lại ở lịch sử.
- Ghi chú gắn với **từng bill/ảnh**, **tối đa 1000 ký tự**. UI: Text + decorations in-memory. **Cách lưu SQLite/file: chưa chỉ định.**
- **Bảng SQLite, migration, retention, tên session: chưa chỉ định.**

---

## 10. Nền tảng và cảm giác

- Build hiện tại: **Windows**. macOS nằm trong phạm vi sản phẩm, chưa phải trọng tâm hiện tại.
- Title bar hiện đại, cửa sổ bo tròn, mềm.
- Mật độ mặc định **thoáng**; compact là tùy chọn.
- UI tiếng Việt; i18n để sau, không chặn kiến trúc chuỗi (khóa ổn định — khi làm i18n).

---

## 11. Crate (khớp repo hiện tại)

```text
crates/app         → một cửa sổ, Root, TitleBar, compose màn
crates/bills       → session, bill, lịch sử, Carousel, preview, ghi chú Editor, xuất Excel
crates/components  → IconButton, RTE (Editor + decorations + toolbar)
crates/ocr         → job OCR cloud, hủy job, trạng thái (không UI trừ khi thêm view)
crates/shared      → contract dùng chung nhiều crate
```

Settings full-page: compose từ `app` hoặc capability riêng **khi** có đủ mục cài đặt được chỉ định; chưa tách crate settings.

---

## 12. Chưa chỉ định

Không triển khai các mục này cho đến khi có chỉ định:

1. Nội dung **StatusBar**
3. Mục **menu bar**
4. Mục **Sidebar** (chỉ có chỗ đặt, chưa có item)
5. Schema bảng OCR / cột Excel / cách edit ô
6. Field **Settings** ngoài theme và mật độ
7. Cấu hình OpenAI-compatible API trên UI (endpoint, model, khóa, …)
8. Tiêu chí **filter/sort** ngoài tìm theo tên
9. Timeout **Alert** (giây)
10. Schema SQLite, cách đặt tên session, vòng đời file ảnh, **cách lưu ghi chú Text + decorations**
11. Cách decode/convert **HEIC**
12. Hành vi kéo-thả khi file không hợp lệ (ngoài Alert/Notification chung)
13. Bố trí nút Xuất Excel trên từng trang
14. Tabs dùng để tách gì (nhiều session? ảnh/preview?)
15. Nội dung Command palette ngoài “hướng tìm kiếm”
16. Chi tiết bo góc cửa sổ (bán kính) — chỉ có yêu cầu cảm giác bo tròn
17. Kế hoạch cloud dữ liệu (chỉ “chừa chỗ”)
18. i18n (chỉ “sau này”)
19. Hành vi macOS (chỉ có trong phạm vi sản phẩm, trọng tâm Windows)

---

## 13. Thuật ngữ

| Term | Nghĩa trong sản phẩm |
| --- | --- |
| Bill | Một ảnh hóa đơn / bản biểu trong session |
| Session | Nhóm nhiều bill; đơn vị list lịch sử |
| Kết quả đã chốt | Bản OCR cuối cùng lưu, mở lại từ lịch sử |
| Preview | Bảng kết quả trên màn OCR, sửa được |
| Full-page settings | Thay nội dung cửa sổ, không window mới |
| Ghi chú | Một Editor catalog + decorations; tối đa 1000 ký tự; Text không Markdown; lệnh §4.1; chỉ soạn trên màn OCR; lịch sử không hiện |
