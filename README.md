# Thử nghiệm OCR hóa đơn tiếng Việt

Ứng dụng thử nghiệm nhận dạng ảnh hóa đơn tiếng Việt, bao gồm chữ viết tay, bằng API cloud và giao diện Streamlit. Backend sử dụng API Chat Completions tương thích OpenAI với đầu vào ảnh; cấu hình mặc định thử nghiệm với OpenAI. Model phải hỗ trợ đầu vào hình ảnh. Kết quả cần được kiểm tra thủ công và chưa được đánh giá về độ chính xác trên dữ liệu thực tế.

## Cấu hình và chạy

Yêu cầu Python 3.12.14, uv, kết nối mạng và API key hợp lệ. Sao chép `.env.example` thành `.env`, điền các giá trị:

- `OPENAI_BASE_URL`: địa chỉ gốc API, mặc định ví dụ là `https://api.openai.com/v1`.
- `OPENAI_MODEL`: tên model có khả năng xử lý ảnh, ví dụ `gpt-4o-mini`.
- `OPENAI_API_KEY`: khóa API của nhà cung cấp.

Biến môi trường hệ thống có cùng tên được ưu tiên hơn giá trị trong `.env`. Không đưa `.env` vào quản lý phiên bản. Khi đổi nhà cung cấp, endpoint phải tương thích OpenAI Chat Completions và hỗ trợ `image_url` dạng data URL; không phải mọi API cloud đều tương thích.

```bash
cp .env.example .env
uv sync
uv run python tools/ping_endpoint.py
uv run streamlit run app.py -- --concurrency 3 --max-rpm 60 --ratio 0.8
```

Các flag sau `--` cấu hình số request đồng thời (mặc định 3), max RPM (mặc định 60) và tỷ lệ sử dụng (mặc định 0.8). Mỗi cửa sổ trượt 60 giây giới hạn `floor(max_rpm × ratio)` lượt gửi, bao gồm retry. Mỗi ảnh được thử tối đa 3 lần. Giới hạn dùng chung giữa các phiên trong cùng một tiến trình, không dùng chung giữa nhiều tiến trình hoặc máy; giới hạn của nhà cung cấp có thể được chia sẻ với ứng dụng khác.

Công cụ `tools/ping_endpoint.py` gọi API lấy metadata của model đã cấu hình, không gửi ảnh hay thực hiện suy luận; một số nhà cung cấp không hỗ trợ endpoint này dù hỗ trợ Chat Completions. Thành công không đảm bảo model có quyền xử lý ảnh. Loguru ghi sự kiện vào stderr; Rich in traceback đầy đủ khi có lỗi, không in biến cục bộ. Thông báo lỗi từ thư viện hoặc nhà cung cấp vẫn có thể chứa thông tin nhạy cảm: bảo vệ log và kiểm tra trước khi chia sẻ.

**Lưu ý dữ liệu:** Khi nhấn **Nhận dạng**, ảnh hóa đơn được gửi tới endpoint đã cấu hình và có thể phát sinh chi phí. Chỉ sử dụng dữ liệu được phép chia sẻ với nhà cung cấp; xem xét chính sách lưu trữ dữ liệu và bảo mật của họ trước khi sử dụng.

Ứng dụng xử lý nhiều ảnh PNG, JPEG hoặc WebP, tối đa 40 triệu điểm ảnh mỗi ảnh; chưa hỗ trợ PDF. Trước khi gửi API, ảnh vượt 1024 × 1024 được thu nhỏ vừa trong giới hạn này, giữ tỷ lệ; ảnh nhỏ hơn không được phóng to. Kết quả là văn bản chưa được xác thực, không phải dữ liệu hóa đơn có cấu trúc. Sau khi nhận dạng, chỉnh sửa trực tiếp Markdown ở khung bên trái và xem bản render bên phải. Nội dung sửa được giữ trong phiên Streamlit, không được lưu lâu dài và bị xóa khi đổi hoặc bỏ ảnh.

Mục **Xuất Excel** gộp các bảng Markdown hiện tại của tất cả ảnh trong phiên vào một file, theo thứ tự ảnh và bảng; mỗi bảng một sheet, các đoạn ngoài bảng không được xuất. Ảnh bị lỗi hoặc không có bảng sẽ không có sheet. Có thể sửa tên file và tên từng sheet. Nội dung ô được ghi dưới dạng văn bản hiển thị, không tự chuyển thành số hoặc ngày; các hàng thiếu ô được bổ sung ô trống, ô thừa bị bỏ theo quy tắc bảng GFM. Tên sheet giữ theo thứ tự bảng khi chỉnh sửa, nên hãy kiểm tra tên khi thêm hoặc xóa bảng.

## Chạy bằng Docker Compose

Cần Docker, Docker Compose và Tailscale. Bật MagicDNS và HTTPS Certificates trong trang quản trị Tailscale theo [hướng dẫn Tailscale](https://tailscale.com/docs/how-to/set-up-https-certificates); việc cấp chứng chỉ đưa tên máy và tailnet vào Certificate Transparency log công khai. Sao chép `.env.example` thành `.env`, điền cấu hình API, `TAILSCALE_IP` là IPv4 máy chủ (xem `tailscale ip -4`) và `TAILSCALE_HOSTNAME` là tên DNS đầy đủ của máy, ví dụ `abc.example.ts.net`. Docker phải hỗ trợ bind trực tiếp IP Tailscale.

Trên máy chủ, trong thư mục chứa Compose, cấp chứng chỉ vào thư mục mới (có thể cần `sudo` tùy quyền Tailscale), sau đó đặt chứng chỉ và khóa tại `certs/server.crt` và `certs/server.key`. Các lệnh sau từ chối ghi đè file hiện có:

```bash
mkdir -p certs
TS_HOST=abc.example.ts.net  # thay bằng tên DNS thực tế
if [ ! -e certs/server.crt ] && [ ! -e certs/server.key ]; then
  (umask 077; tailscale cert --cert-file certs/server.crt --key-file certs/server.key "$TS_HOST")
else
  printf 'Chứng chỉ hoặc private key đã tồn tại; không ghi đè.\n' >&2
fi
docker compose up --build -d
```

Truy cập `https://<TAILSCALE_HOSTNAME>/ocr/`, không dùng IP cho HTTPS vì chứng chỉ được cấp cho tên DNS. Nginx chỉ công bố cổng 443 trên IP Tailscale; Streamlit chỉ nằm trong mạng Compose. MagicDNS, chính sách Tailscale và firewall phải cho phép truy cập, bao gồm phân giải DNS từ chính máy chủ để health check hoạt động.

Chứng chỉ Let's Encrypt có hạn; `tailscale cert` không tự gia hạn các file đã xuất. Thiết lập gia hạn trước ngày hết hạn, cấp vào file tạm được bảo vệ, kiểm tra chứng chỉ và khóa rồi thay thế cặp file hiện tại. Sau khi thay, phải tạo lại container Nginx để mount lại file và sử dụng chứng chỉ mới: với Compose chạy trực tiếp, dùng `docker compose up -d --no-deps --force-recreate nginx`. Với CI/CD, thực hiện tương tự bằng đúng các file Compose snapshot của bản hiện tại, project name và biến môi trường triển khai; không chạy `docker compose up` tùy ý từ checkout khác. Kiểm tra HTTPS sau khi tạo lại. Không có tác vụ gia hạn tự động được cài bởi dự án này.

`.env` và `certs/` không được đưa vào image; Nginx mount cert và private key chỉ đọc. Bảo vệ private key và không chia sẻ nó. Để cấu hình rate limiter khi dùng Compose, thêm `command: ["--", "--concurrency", "3", "--max-rpm", "60", "--ratio", "0.8"]` vào service `app` trong một Compose override. Mỗi container có rate limiter riêng.

## CI/CD qua GitHub

Workflow `.github/workflows/ci-deploy.yml` kiểm thử pull request và push lên `main` trên GitHub-hosted runner; chỉ push `main` qua CI mới deploy. Image ứng dụng được build, smoke test và chuyển bằng artifact của chính workflow run, không build lại trên máy đích. Artifact được giữ một ngày và có thể phát sinh chi phí lưu trữ; xem hạn mức tài khoản trước khi sử dụng.

Thiết lập repository private và bảo vệ `main` bằng review và CI; chỉ cho người tin cậy sửa workflow, mã và cấu hình triển khai. Trên máy Linux x86-64 đích, cài Docker Engine, Docker Compose plugin từ **2.24.4** trở lên, Python 3, `gh`, Tailscale và GitHub Actions self-hosted runner chuyên dụng gắn nhãn `ocr-deploy` (ngoài các nhãn mặc định `self-hosted`, `linux`, `x64`). Tài khoản runner cần quyền dùng Docker và ghi vào thư mục triển khai. Quyền Docker tương đương quyền quản trị máy: không dùng runner này cho mã pull request không tin cậy, và bảo vệ máy, workspace, log cùng quyền đăng ký runner.

Tạo repository variable `DEPLOY_DIR` là đường dẫn tuyệt đối tới thư mục đã tồn tại trên máy đích. Trong thư mục này chuẩn bị `.env` với các biến API, `TAILSCALE_IP` là IPv4 Tailscale thực tế, `TAILSCALE_HOSTNAME` là tên DNS đầy đủ của máy, và `certs/server.crt`, `certs/server.key` khớp tên DNS như hướng dẫn trên. Không đưa các tệp này vào Git hoặc artifact. Có thể đặt `compose.override.yaml` tại đây để cấu hình bổ sung; override được chụp cùng cấu hình từng bản, nhưng image ứng dụng và đường dẫn cert được overlay triển khai áp dụng sau cùng. Kiểm tra override cẩn thận vì nó được chạy với quyền Docker.

Deploy được tuần tự hóa; workflow bỏ qua commit đã cũ khi kiểm tra `main`, nhưng push mới vẫn có thể xảy ra ngay sau lần kiểm tra. Script lưu cấu hình tại `releases/<commit>` và metadata bản khỏe tại `current.json`; không xóa `.env`, cert hay override. Nó xác thực HTTPS qua Nginx bằng CA hệ thống và tên DNS đã cấu hình, kiểm tra health và image đang chạy. Nếu áp dụng hoặc health thất bại, script thử khôi phục bản khỏe trước đó và workflow vẫn báo lỗi. Lần đầu không có bản để khôi phục; rollback cũng có thể thất bại nếu image cũ bị xóa hoặc Docker/cấu hình hỏng. Không xóa image cũ khi còn cần rollback. Snapshot theo commit không bị ghi đè, vì vậy chạy lại cùng commit sẽ bị từ chối. Xem log workflow và log Docker trên máy đích khi lỗi; log có thể chứa thông tin nhạy cảm. Restart container làm mất trạng thái phiên Streamlit.

Cấu hình GitHub, đăng ký runner và cấp quyền truy cập máy đích phải được thực hiện riêng; kiểm thử giả lập không chứng minh deploy thực tế hoặc HTTPS qua Tailscale hoạt động.

## Kiểm thử

```bash
uv run pytest -q
uv run pytest tests/test_ocr.py::test_recognize_sends_image_and_preserves_vietnamese -q
uv run ruff check .
```

System prompt yêu cầu Markdown dạng bảng có hàng tiêu đề và hàng phân cách, không bọc trong khối mã, để hiển thị bằng `st.markdown`. Đây là hướng dẫn cho model, không phải kiểm tra cú pháp hay bảo đảm model luôn tuân thủ. Unit test dùng ảnh tổng hợp và giả lập client API; không gửi request mạng và không đo chất lượng OCR.
