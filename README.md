# heroicons-cli

`heroicons-cli` là công cụ dòng lệnh trong workspace để sao chép SVG từ trang [Heroicons](https://heroicons.com/) vào thư mục cục bộ. Công cụ mở Google Chrome ở chế độ headless, lần lượt chọn bốn biến thể và sử dụng thao tác **Copy SVG** của trang cho từng biểu tượng.

## Yêu cầu

- Rust và Cargo có thể xây dựng workspace (edition Rust 2024).
- Google Chrome hỗ trợ chế độ `--headless=new`. Công cụ khởi chạy Chrome riêng với hồ sơ tạm; không cần dùng hồ sơ trình duyệt cá nhân.
- Kết nối mạng để tải trang Heroicons mặc định. Trang phải cho phép công cụ truy cập các tab, điều khiển sao chép và clipboard như cách triển khai hiện tại yêu cầu.

Đường dẫn Chrome mặc định phụ thuộc hệ điều hành:

| Hệ điều hành | Giá trị mặc định |
| --- | --- |
| macOS | `/Applications/Google Chrome.app/Contents/MacOS/Google Chrome` |
| Windows | `%PROGRAMFILES%\Google\Chrome\Application\chrome.exe`; nếu biến `PROGRAMFILES` không được đặt, dùng `C:\Program Files` |
| Khác | `google-chrome`, được tìm theo `PATH` |

Nếu Chrome được cài ở nơi khác, chỉ định tệp thực thi bằng `--chrome`.

## Sử dụng

Từ thư mục gốc của repository:

```sh
cargo run -p heroicons-cli -- --help
cargo run -p heroicons-cli --
```

Lệnh thứ hai truy cập `https://heroicons.com/` và ghi vào `assets/icons` tương đối với **thư mục làm việc hiện tại**, không phải luôn tương đối với vị trí mã nguồn. Khi chạy từ thư mục khác, hãy chọn thư mục làm việc hoặc đường dẫn `--output` phù hợp; Cargo cũng cần tìm được workspace, chẳng hạn qua `--manifest-path` đặt trước dấu `--`.

Ví dụ chỉ định Chrome và thư mục đầu ra:

```sh
cargo run -p heroicons-cli -- --chrome "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome" --output /tmp/heroicons-export
```

### Tùy chọn

| Tùy chọn | Ý nghĩa |
| --- | --- |
| `--output DIR` | Thư mục đầu ra; mặc định `assets/icons`. Đường dẫn tương đối được tính từ thư mục làm việc hiện tại. |
| `--chrome PATH` | Tệp thực thi Chrome; mặc định theo hệ điều hành ở trên. |
| `--url URL` | Trang để mở; mặc định `https://heroicons.com/`. Trang thay thế phải tương thích với các điều khiển mà công cụ tìm kiếm. |
| `--help` | In hướng dẫn sử dụng rồi thoát, không khởi chạy Chrome. |

Các tùy chọn nhận giá trị ở đối số tiếp theo; đặt đường dẫn có dấu cách trong dấu ngoặc kép. Đối số không nhận diện hoặc thiếu giá trị gây lỗi và trả mã thoát khác 0.

## Kết quả và lưu ý

Các SVG được ghi theo cấu trúc:

```text
<output>/
├── outline/<tên>.svg
├── solid/<tên>.svg
├── mini/<tên>.svg
└── micro/<tên>.svg
```

Công cụ tạo thư mục khi cần và ghi đè tệp SVG trùng đường dẫn. Các tệp khác không bị xóa, kể cả các tệp cũ không còn xuất hiện trên trang. Mỗi biến thể hoàn tất sẽ in số biểu tượng đã sao chép. Nếu xảy ra lỗi giữa chừng, các tệp đã ghi vẫn có thể còn lại; quá trình không được thực hiện như một giao dịch hoàn tác.

Công cụ phụ thuộc vào cấu trúc và nhãn hiện tại của trang, bao gồm bốn tab và điều khiển có nhãn `Copy SVG`; thay đổi phía trang có thể làm xuất thất bại. Nội dung clipboard được kiểm tra sơ bộ là SVG trước khi ghi, không phải kiểm định SVG đầy đủ. Công cụ cấp quyền clipboard cho origin của URL trong phiên Chrome tạm, rồi đọc nội dung do trang sao chép. Chrome và hồ sơ tạm được dọn khi tiến trình kết thúc bình thường qua cơ chế hủy tài nguyên; việc bị cưỡng bức dừng có thể để lại tài nguyên tạm.

## Kiểm thử

```sh
cargo test -p heroicons-cli
```

Kiểm thử tích hợp chạy Chrome theo đường dẫn mặc định của hệ điều hành và dùng trang HTTP giả lập trên máy cục bộ, không kiểm tra trực tiếp trang Heroicons đang hoạt động. Kiểm thử bao gồm bốn biến thể, ghi đè tệp trùng tên, giữ tệp không liên quan và từ chối đối số không hợp lệ. Do đó cần Chrome ngay cả khi không truy cập trang thật.

## Giấy phép biểu tượng

Tệp [`assets/LICENCE`](assets/LICENCE) chứa giấy phép MIT và thông báo bản quyền Tailwind Labs, Inc. Giấy phép yêu cầu giữ thông báo bản quyền và thông báo cấp phép trong mọi bản sao hoặc phần đáng kể của phần mềm được cấp phép; xem toàn văn tệp để biết các điều kiện và tuyên bố miễn bảo đảm.
