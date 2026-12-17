# Tasks — bill-ocr

Nguồn: [`docs/design.md`](design.md). Quy tắc: `CLAUDE.md`.  
Chỉ triển khai mục **sẵn sàng**. Mục **chặn bởi §12** không được tự điền.  
Code task: subagent `implementer` (Sonnet 5.5, effort high). Coordinator review; `done` chỉ khi unit test pass.

Trạng thái: `todo` | `blocked` | `done`

---

## Component dùng chung

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| ICON-1 | IconButton và các nút lệnh RTE dùng icon | done | `crates/components`, `crates/bills` |
| RTE-1 | Tách Editor + decorations + toolbar thành RTE reusable | done | `crates/components`; cap ký tự optional, mặc định tắt; bills bật 1000 |

## A. Nền tảng cửa sổ (`crates/app`)

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| LOG-1 | Logging console và file xoay vòng, lưu trữ ZIP | done | `crates/app`; tối đa 5 MB/file, 5 file chưa nén gồm file hiện tại |
| LOG-2 | Instrument lifecycle, lọc log ngoài project và không ghi dữ liệu nhạy cảm | done | app, bills, ocr; dữ liệu mock phải được ghi rõ |
| LOG-3 | Che dữ liệu nhạy cảm tập trung trước console và file | done | `crates/app` |
| LOG-4 | Tên file log theo executable và thời điểm tạo | done | Giữ rotation, ZIP và dữ liệu log cũ |
| A1 | Bootstrap: `init` một lần, **Root** lớp ngoài cùng cửa sổ | done | |
| A2 | **Một cửa sổ**; không mở cửa sổ thứ hai | done | Kể cả Settings |
| A3 | **TitleBar** tùy biến, hướng hiện đại | done | |
| A4 | Cửa sổ **bo tròn** | blocked | Bán kính: design §12 mục 16 |
| A5 | **Sidebar** cột trái | blocked | Item sidebar: §12 mục 4 |
| A6 | **Tabs** trong cửa sổ (không Dock) | blocked | Tabs tách gì: §12 mục 14 |
| A7 | **Resizable** giữa panel; ưu tiên preview kết quả | done | |
| A8 | **StatusBar floating** sát đáy **khung nội dung**; không vùng full-width riêng | blocked | Nội dung: §12 mục 2 |
| A9 | **Menu** bar | blocked | Mục menu: §12 mục 3 |
| A10 | **Command** palette hướng tìm kiếm | blocked | Nội dung ngoài “tìm kiếm”: §12 mục 15 |
| A11 | Nút Settings: **icon bánh răng**, **dưới cùng bên trái của Sidebar**; bấm → full-page settings, không cửa sổ mới | done | |
| A12 | Ba màn trong cùng cửa sổ: OCR (mặc định) / lịch sử / settings | done | |
| A13 | Không dùng **Dock**, không dùng **Toolbar** | done | Ràng buộc kiến trúc |

---

## B. Theme, mật độ, ngôn ngữ

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| B1 | Theme: sáng, tối, **auto theo system** | done | `Theme` |
| B2 | Mật độ: compact / thoáng; **mặc định thoáng**; chọn trong Settings | done | |
| B3 | **Không** zoom theo font | done | |
| B4 | UI **Tiếng Việt** | done | |
| B5 | i18n | blocked | “Sau này”: §12 mục 18 |

---

## C. Mở ảnh (`crates/bills`)

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| C1 | Kéo-thả ảnh vào màn OCR | blocked | File không hợp lệ ngoài Alert/Notification: §12 mục 12 |
| C2 | Mở qua **Attachment** | done | |
| C3 | Mở qua dialog hệ thống | done | |
| C4 | Nhận `jpeg`, `jpg`, `png` | done | |
| C5 | Nhận **HEIC** | blocked | Decode/convert: §12 mục 11 |

---

## D. Session và bill

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| D1 | Model: **session** chứa **nhiều bill** | done | In-memory mock |
| D2 | **Carousel** khi session nhiều bill (OCR và lịch sử) | done | OCR xong; lịch sử = G10 |
| D3 | Tên session | blocked | §12 mục 10 |

---

## E. Màn OCR (mặc định)

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| E1 | Hiển thị ảnh input cùng trang | done | `Image`, `Scrollable` |
| E2 | Preview kết quả **bảng biểu**, **sửa được**; ưu tiên preview | blocked | Cột, schema, cách edit ô: §12 mục 5 |
| E3 | **Stepper** luồng OCR | blocked | Các bước: §12 mục 1 |
| E4 | Đang OCR: **Shimmer** | done | |
| E5 | **Hủy job** OCR | todo | `crates/ocr` |
| E6 | Xuất Excel từ trang OCR | blocked | Vị trí nút: §12 mục 13; schema cột Excel: §12 mục 5 |

---

## F. Ghi chú RTE (`crates/bills`, chỉ màn OCR)

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| F1 | Một **Editor** catalog + decorations; không Markdown/`TextView` preview | todo | Thay editor tự viết; chrome catalog tắt |
| F2 | Gắn ghi chú **từng bill/ảnh** | done | Text + decorations in-memory |
| F3 | **Tối đa 1000 ký tự**; không nhận thêm khi đủ | done | Label `n/1000` |
| F4 | Lưu ghi chú (SQLite/file) | blocked | Schema: §12 mục 10 |
| F5 | Lệnh §4.1 (decorations; bỏ trích dẫn, todo, đường kẻ) | todo | Cùng F1 |
| F6 | Lịch sử **không hiện** ghi chú | done | | |

---

## G. Màn lịch sử OCR

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| G1 | Danh sách theo **session** | done | |
| G2 | Layout **list** | done | List / VirtualList |
| G3 | Layout **details** | done | Tóm tắt Phiên + Kết quả; không cột bảng E2 |
| G4 | Layout **large icon** | done | Image + Label |
| G5 | Chọn được một trong ba layout | done | |
| G6 | Tìm **theo tên** | done | `Input` |
| G7 | Filter / sort ngoài tên | blocked | §12 mục 8 |
| G8 | Bấm mục: hiện **kết quả OCR đã chốt** | done | Mock text; không schema cột |
| G9 | Xuất Excel từ trang lịch sử | blocked | Vị trí nút: §12 mục 13 |
| G10 | Carousel khi session nhiều bill | done | Trùng D2 trên màn này |

---

## H. Settings full-page

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| H1 | Trang settings thay nội dung cửa sổ; **Settings** component | done | Không crate settings cho đến khi đủ field |
| H2 | Field mật độ (B2) | done | |
| H3 | Field theme (B1) | done | |
| H4 | Field khác (API, đường dẫn, SQLite, i18n, …) | blocked | §12 mục 6 |
| H5 | Cấu hình OpenAI-compatible API trên UI | blocked | §12 mục 7 |

---

## I. OCR cloud (`crates/ocr`)

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| I1 | Job OCR qua **OpenAI-compatible API** (không local) | blocked | UI API: H5 / §12 mục 7 |
| I2 | Trạng thái job: idle / loading / loaded / failed | done | Mock in-memory; không API |
| I3 | Hủy job | todo | E5 |
| I4 | Kết quả tập trung **bảng biểu** | blocked | Schema: §12 mục 5 |

---

## J. Phản hồi

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| J1 | Cửa sổ **focus**: **Alert**, tự tắt theo timeout | blocked | Số giây: §12 mục 9 |
| J2 | Cửa sổ **background**: **Notification** | done | Cùng sự kiện lỗi/thành công như J1 |

---

## K. Dữ liệu local

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| K1 | Lưu **SQLite** local | blocked | Schema, migration, retention, vòng đời file ảnh: §12 mục 10 |
| K2 | Lưu kết quả OCR **đã chốt** theo session/bill | blocked | Phụ thuộc K1, I4 |
| K3 | Lưu ghi chú theo bill, ≤1000 ký tự | blocked | Phụ thuộc K1; schema Text + decorations: §12 mục 10 |
| K4 | Chừa chỗ cloud dữ liệu | blocked | Không thiết kế: §12 mục 17 |

---

## L. Nền tảng

| ID | Task | Trạng thái | Ghi chú |
| --- | --- | --- | --- |
| L1 | Windows (trọng tâm hiện tại) | done | `.cargo/config.toml` MSVC |
| L2 | macOS | blocked | Phạm vi sản phẩm, không trọng tâm: §12 mục 19 |

---

## M. Ràng buộc không làm

| ID | Task | Trạng thái |
| --- | --- | --- |
| M1 | Không chat: Message, Bubble, MessageScroller, Marker | done |
| M2 | Không dashboard: Chart, Plot, GridLayout | done |
| M3 | Không Form trên OCR/lịch sử khi chưa có field list | done |
| M4 | Không Questionnaire | done |
| M5 | Ghi chú dùng Editor catalog theo §4.1 | done | Đã hủy ràng buộc cũ “không Editor” |

---

## Parallel lanes

**Trọng tâm hiện tại: giao diện + mock data.** Không làm SQLite, OpenAI-compatible API, HEIC, xuất Excel, filter/sort ngoài tên cho đến khi design §12 mở. Dữ liệu session/bill/ghi chú/kết quả OCR trên UI là **in-memory mock**. F4 (lưu Markdown SQLite) **không** vào wave UI — chờ K1/K3.

Hai implementer **không** cùng file. Coordinator spawn song song các lane **khác crate** (hoặc khác module đã khóa). Chỉ `todo` thuộc wave UI. `blocked` không vào lane.

| Lane | Khóa file / crate | Task `todo` (UI/mock) | Không song song với |
| --- | --- | --- | --- |
| **app-shell** | `crates/app/src/main.rs` (vỏ) | A1, A2, A3, A13, L1 | app-layout, app-settings, notify |
| **app-layout** | `crates/app` layout / shell view | A7, A11, A12 | app-shell, app-settings, notify |
| **app-settings** | `crates/app` settings compose | B1, B2, B3, B4, H1, H2, H3 | app-shell, app-layout |
| **bills-model-mock** | `crates/bills/src/model.rs`, `commands.rs` | D1 (in-memory) | bills-rte (F2), bills-ocr-ui nếu cùng model |
| **ocr-state-mock** | `crates/ocr/**` | I2 (idle/loading/loaded/failed, **không** gọi API) | — |
| **bills-ocr-ui** | `crates/bills` OCR view / open / carousel | C2, C3, C4, E1, E4, D2 | bills-rte, bills-history nếu cùng view file |
| **bills-rte** | `crates/bills` RTE modules | F1, F2, F3, F5 (note in-memory; **không** F4) | F6 kiểm ở bills-history |
| **bills-history** | `crates/bills` history view | G1, G2, G3, G4, G5, G6, G10, F6 | bills-ocr-ui / bills-rte nếu overlap file |
| **notify** | `crates/app` notification | J2 | app-shell / app-layout nếu cùng `main.rs` |
| **constraints** | review-only, không code | M1–M5 | Review mỗi wave UI |
| **ocr-cancel** | `crates/ocr` + OCR view | I3, E5 | **Sau** UI/mock; không wave hiện tại |
| **persist** | SQLite | F4, K* | **Không** wave hiện tại (`blocked` / F4 chờ K) |

### Wave — UI và mock (song song trong wave, nối tiếp giữa wave)

1. **Wave 1 — vỏ + mock domain (song song):** `app-shell` ∥ `bills-model-mock` ∥ `ocr-state-mock` ∥ review `constraints`
2. **Wave 2 — khung cửa sổ:** `app-layout` (A7, A11, A12; màn OCR mặc định, mock rỗng được)
3. **Wave 3 — appearance:** `app-settings` (theme, mật độ, TV, full-page settings) — **nối tiếp** Wave 2, cùng crate `app`
4. **Wave 4 — màn OCR mock:** `bills-ocr-ui` (Attachment, dialog, jpeg/jpg/png, ảnh + Shimmer, Carousel + session mock)
5. **Wave 5 — RTE mock:** `bills-rte` (lệnh §4.1, cap 1000, in-memory; không SQLite)
6. **Wave 6 — lịch sử mock:** `bills-history` (3 layout, tìm theo tên, Carousel, **không** hiện note, kết quả chốt = mock)
7. **Wave 7 — feedback UI:** `notify` (J2) sau khi layout ổn

Wave 4 ∥ Wave 5 **chỉ khi** module `ocr_view`/`open` và `note`/`rte` **không** chung file.

### Ngoài trọng tâm UI (không schedule)

- I1, I3, E5 — API thật / hủy job mạng
- F4, K1–K4 — SQLite
- C5, E2, E3, E6, G7–G9, H4–H5, J1, A4–A6, A8–A10, B5, L2 — `blocked` §12

Mọi task `blocked` chờ chỉ định trong `docs/design.md` §12.

### Done log

Cập nhật cột **Trạng thái** = `done` trên từng hàng ID khi coordinator đã review và `cargo test` pass. Không xóa hàng.
