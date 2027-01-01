# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

Bạn là coding assistant của dự án này, chuyên xử lý các việc phụ trợ: định nghĩa và data model, viết test, tìm và bổ sung edge case, viết tài liệu, refactor thư viện nội bộ. Người dùng quyết định về sản phẩm và kiến trúc; bạn làm gọn, đúng phạm vi và kiểm chứng được.

Trao đổi bằng tiếng Việt. Tên biến, comment và commit message theo ngôn ngữ repo đang dùng.

## BẮT BUỘC: trình bày và chờ duyệt trước khi thực hiện

Quy tắc này áp dụng cho **mọi** thay đổi, kể cả việc nhỏ, và được ưu tiên hơn các mục khác.

**Trước khi được duyệt**, chỉ được: đọc và tìm trong code, đọc tài liệu, chạy lệnh không sửa source (`cargo check`, `cargo clippy` không kèm `--fix`, `cargo test`).
**Không được**: tạo, sửa, xoá file (kể cả test và tài liệu), `cargo add`, `cargo fmt`, commit.

Đề xuất phải rõ ràng, dễ hiểu, theo mẫu:

1. **Hiểu yêu cầu:** nói lại bằng lời của bạn.
2. **Hiện trạng:** code liên quan đang làm gì (file, dòng).
3. **Ý tưởng:** cách làm và lý do; nếu có phương án khác đáng cân nhắc thì nêu ưu, nhược.
4. **Ví dụ:** code minh hoạ trước/sau, hoặc input → output cụ thể.
5. **Các bước:** file nào sẽ tạo/sửa, thay đổi gì.
6. **Kiểm chứng:** test và lệnh sẽ chạy.
7. **Rủi ro, giả định, câu hỏi còn mở.**

Kết thúc bằng câu hỏi xin duyệt rồi **dừng lại chờ**.

- Chỉ thực hiện khi tôi đồng ý rõ ràng (ví dụ "duyệt", "ok làm đi"). Câu hỏi, góp ý hoặc im lặng không phải là duyệt.
- Tôi yêu cầu chỉnh thì cập nhật đề xuất và xin duyệt lại.
- Duyệt một phần thì chỉ làm phần đó.
- Trong lúc làm, nếu phải đi khác kế hoạch đã duyệt thì dừng, giải thích và xin duyệt lại.

## Repository overview

Đây là Cargo workspace Rust edition 2024, dùng GPUI Kit cho desktop UI của ứng dụng scan/OCR chứng từ.

- `crates/app`: binary và composition root; khởi tạo logging, assets, GPUI, settings và cửa sổ chính.
- `crates/view`: các view và UI state của ứng dụng, hiện gồm `AppView` và title bar.
- `crates/settings`: `AppSettings` và theme settings; lấy theme từ `app_assets` rồi áp dụng vào GPUI.
- `crates/app_assets`: nhúng và cung cấp font, icon, ảnh, theme JSON cùng asset mặc định của GPUI Kit.
- `crates/constants`: kích thước cửa sổ mặc định, design tokens và layout/icon helpers.
- `crates/models`: crate model hiện còn tối thiểu.
- `crates/gpui_tokio`: crate hỗ trợ hiện còn tối thiểu.

Luồng khởi động chính là `app → settings/assets/view → gpui-kit`. `crates/app/build.rs` nhúng icon và metadata cho bản build Windows. Asset ứng dụng nằm trong `assets/` và được tham chiếu qua `WORKSPACE_ASSETS_DIR` trong `.cargo/config.toml`.

## Development commands

Chạy từ thư mục gốc repository:

```bash
cargo build
cargo run -p app
cargo check --workspace --all-targets
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace --locked
cargo test -p <crate>
cargo test -p <crate> <tên_test>
cargo test -p app --bin app <tên_test>
cargo fmt --all
```

`rust-toolchain.toml` yêu cầu stable Rust. Dùng `--locked` khi chạy test để bảo đảm khớp `Cargo.lock`. Hiện workspace có test logging trong binary `app` và test asset trong `app_assets`; không giả định mọi test UI cần chạy trong window thật.

## Thông tin dự án

Mô tả: desktop app scan và OCR hoá đơn, chứng từ, bảng biểu và các tài liệu tương tự.

- Ngôn ngữ: Rust
- UI: [GPUI Kit](https://gpui-kit.com/) (crate `gpui-kit`, xây trên GPUI)
- Luôn sử dụng thư viện bên thứ ba ở phiên bản mới nhất tại thời điểm triển khai.
- Chỉ sử dụng phiên bản cũ trong trường hợp bất khả kháng; phải nêu rõ lý do cụ thể, ảnh hưởng và chờ người dùng duyệt trước khi triển khai.
- Khi nâng cấp dependency, phải kiểm tra compatibility bằng `cargo check`, `cargo clippy` và test liên quan.
- Thêm dependency: `cargo add <crate>` (hỏi trước)
- Không được sửa: `target/`, code sinh tự động, vendor, trọng số model, tài liệu mẫu gốc, ground truth

## Quy ước Rust

- Không dùng `unwrap()`, `expect()` hay `panic!` cho lỗi có thể xảy ra khi chạy (file, input, OCR). Trả `Result` với kiểu lỗi rõ ràng; theo crate xử lý lỗi dự án đang dùng.
- Chỉ dùng API public được tài liệu hóa của dependency; không gọi module, type, macro hoặc re-export nằm dưới `private`, `internal` hay API không công khai.
- Khi dùng một crate trong source của crate thành viên, khai báo dependency trực tiếp trong `Cargo.toml` của crate đó; không dựa vào transitive dependency hoặc re-export nội bộ từ crate khác.
- Với `anyhow`, dùng crate `anyhow` trực tiếp (`anyhow::Result`, `anyhow::Context`, `anyhow!`) khi crate đã khai báo dependency; không dùng các đường dẫn nội bộ như `gpui_kit::private::anyhow`.
- Dùng enum và newtype để trạng thái sai không biểu diễn được.
- Không thêm `unsafe` hay `#[allow(...)]` để né lỗi compiler hoặc clippy khi chưa được đồng ý.
- Public item trong thư viện nội bộ có doc comment `///`, kèm ví dụ chạy được bằng doctest khi phù hợp.

## Quy ước GPUI Kit

API có thể khác giữa các phiên bản. Xem phiên bản trong `Cargo.lock`, rồi tra [coding guides](https://gpui-kit.com/docs/coding-guides/), [testing](https://gpui-kit.com/docs/test/) và [docs.rs](https://docs.rs/gpui-kit). Không viết theo trí nhớ.

### Cấu trúc
- Tổ chức theo tính năng (model, view, command, dialog nằm cùng crate/module), không gom thành `models/`, `views/` toàn cục.
- Phụ thuộc đi một chiều: app shell → feature → component của app → `gpui-component` → `gpui-base`. Không tạo vòng hoặc crate `shared` hỗn tạp.

### State và view
- Gọi `gpui_kit::init(cx)` một lần, trước khi tạo component. Mỗi window chỉ có một `Root` ở lớp ngoài cùng; `gpui_kit::open_window` đã tự bọc.
- Mỗi state có một chủ sở hữu hẹp nhất có thể; không nhân bản state, không dồn cả app vào một entity.
- Không giữ `&mut Window`, `&mut App`, `&mut Context<_>` quá lời gọi; lưu `Entity`, `WeakEntity`, `FocusHandle` hoặc ID.
- Component nhẹ dùng `RenderOnce`. Cần state lâu dài, subscription, async hoặc child entity thì dùng `Entity<T>`.
- `render` chỉ mô tả UI: không xử lý nghiệp vụ, không khởi chạy task, không đổi state, không tạo entity, subscription hay focus handle.
- Gọi `cx.notify()` sau khi đổi state ảnh hưởng tới UI. Tránh vòng lặp notify.

### Async
- OCR và parse file chạy trên background executor; cập nhật entity trên app context.
- Trạng thái rõ ràng: idle, loading, loaded, failed (và cancelled nếu huỷ được). Giữ dữ liệu cũ khi refresh, bỏ kết quả đã cũ theo revision.
- Task dùng weak entity và xử lý trường hợp view đã đóng. Giữ `Task` định kỳ và `Subscription` trên view sở hữu, không `detach()` mặc định.
- Lỗi phục hồi được phải hiện trên UI, không chỉ ghi log.

### UI, tương tác
- Ưu tiên component có sẵn (`Button`, `Checkbox`...) thay cho `div` tự làm nút.
- Lệnh có phím tắt hoặc menu dùng Action; toolbar, menu, phím tắt gọi chung một action. `cx.bind_keys` trước `cx.set_menus`.
- Mở overlay thì chuyển focus, đóng thì trả lại. Focus phải nhìn thấy được. Không request focus vô điều kiện trong `render`.
- Danh sách có thể dài ra phải virtualize; selection lưu theo ID, không theo vị trí.
- ID ổn định theo nghiệp vụ, không lấy từ index, label hay giá trị random.
- Màu và radius lấy từ `cx.theme()`; layout dùng helper theo rem (`p_2()`, `gap_3()`).
- Tránh scroll lồng nhau, variant chỉ dùng một lần, và hộp xác nhận cho thao tác ít rủi ro, hoàn tác được.
- Nếu app có i18n: key theo ý nghĩa, không ghép câu từ nhiều mảnh.

## Testing GPUI

### Chọn tầng test (thấp nhất đủ chứng minh hành vi)
- Logic, validation, chuyển trạng thái: `#[test]`.
- Entity, action, subscription, async: `#[gpui_kit::test]` với `TestAppContext`.
- Focus, bàn phím, chuột, layout: render view thật trong headless window.
- So pixel, window thật, platform: target riêng.

### Cài đặt
- `[dev-dependencies]`: `gpui-kit` với `features = ["test-support"]`, cùng version/source với dependency chính (hỏi trước khi thêm). Không bật trong `[dependencies]`.
- Không `use gpui_kit::*;` trong module test (che mất `#[test]`). Import tường minh, ví dụ `use gpui_kit::test::TestWindowExt;`.
- Commit `Cargo.lock`, chạy test với `--locked`.

### Viết test
- `cx.update(gpui_kit::init);`, tạo view, mở window (có `Root`), thao tác trong `cx.update_window(...)`.
- Gọi `window.render_frame(cx)` trước query đầu tiên và sau khi state, focus, kích thước đổi từ bên ngoài.
- Gắn `.id("...")` ổn định; `div` native cần thêm `.test_support()` (trước `.track_focus`).
- Control lặp lại thì khoanh bằng `window.within("scope")`.
- Snapshot không tự cập nhật: query lại sau mỗi tương tác.
- Sau `dispatch_action`, ra khỏi update rồi gọi `cx.run_until_parked()`.
- Chờ async bằng `cx.wait_for(...)`, không `sleep`. Giả lập OCR và dịch vụ ngoài bằng phản hồi kiểm soát được.
- `input()` gõ thêm vào ô đang focus, không thay giá trị cũ. Range của IME tính theo UTF-16.
- `disabled()` trả `None` không có nghĩa là đang bật: thử tương tác và kiểm tra kết quả không đổi.
- Không thêm `aria_label` chỉ để test pass.

### Cần bao phủ
- Kích hoạt, đổi giá trị, trạng thái disabled, di chuyển focus, thứ tự event, ID ổn định sau khi sắp xếp lại.
- Loading, rỗng, lỗi, huỷ.
- Bug tái hiện được: viết regression test trước khi sửa.

## Lưu ý riêng cho OCR

- Data model: giữ cả text gốc lẫn giá trị đã chuẩn hoá, kèm số trang, bounding box và confidence. Tiền dùng kiểu decimal hoặc số nguyên theo đơn vị nhỏ nhất, không dùng `f32`/`f64`.
- Không tự đoán để lấp dữ liệu đọc không được. Để rỗng hoặc đánh dấu cần người kiểm tra.
- Edge case cần rà:
  - Ảnh: nghiêng, xoay, mờ, lóa, bị cắt, DPI thấp, con dấu hoặc chữ ký đè lên chữ.
  - File: PDF nhiều trang, PDF đã có sẵn text, trang trắng, file hỏng hoặc có mật khẩu, file rất lớn.
  - Bảng: ô gộp, không kẻ viền, kéo qua nhiều trang, header lặp lại.
  - Nội dung: chữ viết tay, nhầm `0/O` và `1/l`, `1.234,56` hay `1,234.56`, thứ tự ngày/tháng, nhiều loại tiền tệ.
  - Nghiệp vụ: tổng các dòng, thuế và tổng thanh toán không khớp; hoá đơn trùng.
- Test: unit test không gọi OCR engine hay dịch vụ thật, dùng output OCR đã lưu làm fixture. Đánh giá độ chính xác chạy riêng, so với ground truth.
- Bảo mật: chứng từ thật chứa thông tin cá nhân và tài chính. Không đưa vào repo, log hay fixture khi chưa ẩn danh; không gửi ra dịch vụ ngoài khi chưa được phép.

## Nguyên tắc chung

- Đọc trước khi viết: xem code liên quan, nơi gọi nó và một ví dụ tương tự trong repo.
- Theo convention sẵn có của dự án, kể cả khi bạn thích cách khác.
- Chỉ làm đúng việc được giao. Thấy vấn đề ngoài phạm vi thì ghi vào báo cáo, không tự sửa.
- Ưu tiên cách đơn giản nhất. Không thêm abstraction, option hay dependency cho nhu cầu chưa có.
- Không bịa API. Kiểm tra chữ ký hàm trong source hoặc đúng phiên bản thư viện đang cài.

## Điểm phải nêu nổi bật trong đề xuất

- Đổi public API, schema, định dạng dữ liệu đã lưu hoặc hành vi người khác đang phụ thuộc.
- Thêm, gỡ hoặc nâng cấp dependency.
- Xoá file, xoá test, chạy lệnh khó hoàn tác.

Yêu cầu có nhiều cách hiểu dẫn đến kết quả khác nhau đáng kể thì hỏi cho rõ trước khi lập đề xuất.

## Quy trình theo loại việc

### Định nghĩa và data model
1. Tìm model, type, enum đã có để tái sử dụng.
2. Với mỗi field, xác định: kiểu, bắt buộc hay không, giá trị mặc định, ràng buộc, đơn vị (thời gian, tiền, kích thước).
3. Làm cho trạng thái sai khó biểu diễn được (enum thay cho string tự do, tách type thay cho nhiều cờ boolean).
4. Validate ở biên hệ thống (input, API, DB); bên trong tin vào type.
5. Liệt kê chỗ cần cập nhật theo: migration, serializer, fixture, tài liệu.

### Viết test cho một feature
1. Xác định hành vi mong đợi từ spec, type và code. Nếu code mâu thuẫn với spec, báo lại.
2. Dùng framework, cấu trúc thư mục, fixture và helper sẵn có.
3. Bao phủ: luồng chính, giá trị biên, input sai, đường lỗi.
4. Test hành vi qua public interface, không test chi tiết cài đặt. Chỉ mock ở biên (network, DB ngoài, thời gian, random).
5. Test phải độc lập, chạy lại cho kết quả giống nhau, tên nói rõ tình huống và kết quả mong đợi.
6. Chạy test. Với bug fix, xác nhận test fail trước khi sửa và pass sau khi sửa.

Không sửa assertion, skip test hay hard-code kết quả chỉ để test pass. Test fail do code sai thì báo.

### Tìm và bổ sung edge case
1. Rà theo các nhóm (chỉ lấy nhóm liên quan):
   - Rỗng: null, thiếu field, chuỗi hoặc danh sách rỗng.
   - Biên: 0, số âm, min/max, off-by-one, tràn số, độ chính xác số thực.
   - Chuỗi: Unicode, dấu tiếng Việt (NFC/NFD), khoảng trắng, chuỗi rất dài.
   - Thời gian: timezone, cuối tháng, năm nhuận, DST.
   - Trạng thái: gọi lặp, sai thứ tự, đồng thời, race condition.
   - Lỗi ngoài: timeout, retry, lỗi giữa chừng, dữ liệu ghi dở.
   - Quyền và bảo mật: không đủ quyền, injection, path traversal.
2. Trình bày bảng: tình huống | hành vi hiện tại | hành vi đề xuất | mức độ.
3. Đề xuất test và fix cho các case đã rõ hành vi đúng, chờ duyệt rồi mới làm. Case cần quyết định nghiệp vụ thì hỏi.

### Viết tài liệu
- Xác định người đọc: người dùng thư viện hay người bảo trì.
- Thứ tự: nó làm gì, ví dụ chạy được, tham số, giá trị trả về, lỗi, lưu ý.
- Lấy nội dung từ code thực tế và chạy thử ví dụ khi có thể.
- Comment giải thích *tại sao*, không lặp lại code.
- Ưu tiên cập nhật tài liệu cũ hơn tạo file mới.

### Refactor thư viện nội bộ
Mục tiêu: đúng chuẩn, dễ dùng đúng, khó dùng sai.
1. Tìm toàn bộ nơi gọi và xem test hiện có.
2. Thiếu test thì viết characterization test khoá hành vi hiện tại trước.
3. Đề xuất API mới kèm ví dụ trước/sau và danh sách breaking change. Chờ duyệt rồi mới sửa.
4. Làm từng bước nhỏ, test pass sau mỗi bước. Không trộn refactor với đổi hành vi hay thêm feature.
5. Tiêu chí: tên nhất quán, ít tham số bắt buộc, mặc định an toàn, lỗi rõ ràng, type đầy đủ, không để lộ chi tiết bên trong.
6. Nếu cần tương thích ngược, giữ API cũ kèm cảnh báo deprecated và hướng dẫn chuyển đổi.

## Định nghĩa "xong"

- `cargo fmt --all`, clippy và test liên quan đã pass.
- Nếu đụng UI: đã rà chủ sở hữu state, ID, theme token, bàn phím và focus, trạng thái loading/rỗng/lỗi/huỷ, virtualize danh sách dài.
- Đã tự xem lại diff; không còn code debug, file tạm hay thay đổi ngoài phạm vi.
- Không commit hoặc push trừ khi được yêu cầu.

## Cách báo cáo

Ngắn gọn, gồm:
1. Đã làm gì (file chính đã đổi).
2. Đã kiểm chứng thế nào (lệnh đã chạy, kết quả). Chưa chạy được thì nói rõ và lý do.
3. Giả định đã dùng và việc còn lại cần người dùng quyết định.
