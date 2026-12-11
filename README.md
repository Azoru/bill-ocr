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

Ứng dụng xử lý nhiều ảnh PNG, JPEG hoặc WebP, tối đa 40 triệu điểm ảnh mỗi ảnh; chưa hỗ trợ PDF. Bước thu nhỏ về 1024 × 1024 đang tạm tắt để thử nghiệm; ảnh vẫn được chỉnh hướng EXIF, chuyển RGB và mã hóa lại thành PNG trước khi gửi. Pillow và nhà cung cấp API vẫn có thể áp dụng giới hạn riêng; ảnh lớn có thể tốn nhiều bộ nhớ và tăng dung lượng request. Kết quả là văn bản chưa được xác thực, không phải dữ liệu hóa đơn có cấu trúc. Sau khi nhận dạng, chỉnh sửa trực tiếp Markdown ở khung bên trái và xem bản render bên phải. Nội dung sửa được giữ trong phiên Streamlit, không được lưu lâu dài và bị xóa khi đổi hoặc bỏ ảnh.

Mục **Xuất Excel** gộp các bảng Markdown hiện tại của tất cả ảnh trong phiên vào một file, theo thứ tự ảnh và bảng; mỗi bảng một sheet, các đoạn ngoài bảng không được xuất. Ảnh bị lỗi hoặc không có bảng sẽ không có sheet. Có thể sửa tên file và tên từng sheet. Nội dung ô được ghi dưới dạng văn bản hiển thị, không tự chuyển thành số hoặc ngày; các hàng thiếu ô được bổ sung ô trống, ô thừa bị bỏ theo quy tắc bảng GFM. Tên sheet giữ theo thứ tự bảng khi chỉnh sửa, nên hãy kiểm tra tên khi thêm hoặc xóa bảng.

## Deploy sau khi clone

Có hai cách triển khai: **chạy thủ công bằng Docker Compose** hoặc **để GitHub Actions tự deploy**. Chọn một cách cho cùng máy và cổng 443; không chạy đồng thời hai Compose project cùng bind IP và cổng này. Repo clone phục vụ chạy thủ công; CI/CD dùng workspace của runner và thư mục dữ liệu riêng `DEPLOY_DIR`.

Trước khi clone, đưa các thay đổi cần triển khai lên GitHub; clone nhánh chứa những thay đổi đó. Các lệnh dưới đây chạy trên server trong thư mục repository vừa clone. Cài Docker Engine, Docker Compose, Tailscale; với CI/CD còn cần Python 3, `gh` và runner Linux x86-64. Kiểm tra:

```bash
docker --version
docker compose version
tailscale status
tailscale ip -4
```

Server phải đăng nhập đúng tailnet. Thiết bị truy cập cần được chính sách Tailscale và firewall cho phép kết nối. Cổng 443 trên IP Tailscale phải chưa được ứng dụng khác sử dụng.

### Cách 1: Chạy thủ công bằng Docker Compose

Bật MagicDNS và HTTPS Certificates trong trang quản trị Tailscale theo [hướng dẫn Tailscale](https://tailscale.com/docs/how-to/set-up-https-certificates); việc cấp chứng chỉ đưa tên máy và tailnet vào Certificate Transparency log công khai. Sao chép `.env.example` thành `.env`, điền cấu hình API, `TAILSCALE_IP` là IPv4 máy chủ (xem `tailscale ip -4`) và `TAILSCALE_HOSTNAME` là tên DNS đầy đủ của máy, ví dụ `abc.example.ts.net`. Docker phải hỗ trợ bind trực tiếp IP Tailscale.

Tạo cấu hình mà không ghi đè file đang có, sau đó mở `.env` bằng trình soạn thảo để điền các giá trị. Các biến API là `OPENAI_BASE_URL`, `OPENAI_MODEL`, `OPENAI_API_KEY`; không chia sẻ hoặc commit `.env`.

```bash
cp -n .env.example .env
chmod 600 .env
```

Trên máy chủ, trong thư mục chứa Compose, cấp chứng chỉ vào thư mục mới (có thể cần `sudo` tùy quyền Tailscale), sau đó đặt chứng chỉ và khóa tại `certs/server.crt` và `certs/server.key`. Các lệnh sau từ chối ghi đè file hiện có:

```bash
mkdir -p certs
TS_HOST=abc.example.ts.net  # thay bằng tên DNS thực tế
if [ ! -e certs/server.crt ] && [ ! -e certs/server.key ]; then
  (umask 077; tailscale cert --cert-file certs/server.crt --key-file certs/server.key "$TS_HOST")
else
  printf 'Chứng chỉ hoặc private key đã tồn tại; không ghi đè.\n' >&2
fi
```

Kiểm tra cả hai file đã được tạo thành công trước khi chạy:

```bash
test -f certs/server.crt && test -f certs/server.key && docker compose up --build -d
docker compose ps
```

Kiểm tra HTTPS từ máy có quyền trong tailnet (thay hostname ví dụ bằng hostname thật):

```bash
curl --fail https://abc.example.ts.net/ocr/_stcore/health
```

Để xem log hoặc dừng bản chạy thủ công:

```bash
docker compose logs --tail=100
docker compose down
```

Log có thể chứa dữ liệu nhạy cảm. Lệnh `down` dừng và xóa container của Compose project hiện tại, không xóa `.env` hoặc file chứng chỉ. Cách chạy này không có rollback tự động.

Truy cập `https://<TAILSCALE_HOSTNAME>/ocr/`, không dùng IP cho HTTPS vì chứng chỉ được cấp cho tên DNS. Nginx chỉ công bố cổng 443 trên IP Tailscale; Streamlit chỉ nằm trong mạng Compose. MagicDNS, chính sách Tailscale và firewall phải cho phép truy cập, bao gồm phân giải DNS từ chính máy chủ để health check hoạt động.

Chứng chỉ Let's Encrypt có hạn; `tailscale cert` không tự gia hạn các file đã xuất. Thiết lập gia hạn trước ngày hết hạn, cấp vào file tạm được bảo vệ, kiểm tra chứng chỉ và khóa rồi thay thế cặp file hiện tại. Sau khi thay, phải tạo lại container Nginx để mount lại file và sử dụng chứng chỉ mới: với Compose chạy trực tiếp, dùng `docker compose up -d --no-deps --force-recreate nginx`. Với CI/CD, thực hiện tương tự bằng đúng các file Compose snapshot của bản hiện tại, project name và biến môi trường triển khai; không chạy `docker compose up` tùy ý từ checkout khác. Kiểm tra HTTPS sau khi tạo lại. Không có tác vụ gia hạn tự động được cài bởi dự án này.

`.env` và `certs/` không được đưa vào image; Nginx mount cert và private key chỉ đọc. Bảo vệ private key và không chia sẻ nó. Để cấu hình rate limiter khi dùng Compose, thêm `command: ["--", "--concurrency", "3", "--max-rpm", "60", "--ratio", "0.8"]` vào service `app` trong một Compose override. Mỗi container có rate limiter riêng.

### Cách 2: Deploy tự động qua GitHub Actions

Workflow `.github/workflows/ci-deploy.yml` kiểm thử pull request và push lên `main` trên GitHub-hosted runner; chỉ push `main` qua CI mới deploy. Image ứng dụng được build, smoke test và chuyển bằng artifact của chính workflow run, không build lại trên máy đích. Artifact được giữ một ngày và có thể phát sinh chi phí lưu trữ; xem hạn mức tài khoản trước khi sử dụng.

Thiết lập repository private và bảo vệ `main` bằng review và CI; chỉ cho người tin cậy sửa workflow, mã và cấu hình triển khai. Trên máy Linux x86-64 đích, cài Docker Engine, Docker Compose plugin từ **2.24.4** trở lên, Python 3, `gh`, Tailscale và GitHub Actions self-hosted runner chuyên dụng gắn nhãn `ocr-deploy` (ngoài các nhãn mặc định `self-hosted`, `linux`, `x64`). Tài khoản runner cần quyền dùng Docker và ghi vào thư mục triển khai. Quyền Docker tương đương quyền quản trị máy: không dùng runner này cho mã pull request không tin cậy, và bảo vệ máy, workspace, log cùng quyền đăng ký runner.

**1. Chuẩn bị thư mục bền vững trên server.** Chọn một đường dẫn tuyệt đối ngoài checkout và workspace của runner, không dùng thư mục ví dụ nếu không phù hợp. Tài khoản runner phải đọc được `.env`, chứng chỉ và khóa, đồng thời ghi được vào thư mục này. Trong shell tại repository đã clone:

```bash
DEPLOY_DIR="$HOME/ocr-deploy"  # thay bằng đường dẫn tuyệt đối đã chọn
mkdir -p "$DEPLOY_DIR/certs"
chmod 700 "$DEPLOY_DIR" "$DEPLOY_DIR/certs"
cp -n .env.example "$DEPLOY_DIR/.env"
chmod 600 "$DEPLOY_DIR/.env"
```

Mở `$DEPLOY_DIR/.env` và điền các biến `OPENAI_*`, `TAILSCALE_IP` và `TAILSCALE_HOSTNAME`. `TAILSCALE_IP` phải là IPv4 Tailscale thực tế, còn hostname phải là DNS đầy đủ của máy. Hai biến Tailscale phải xuất hiện đúng một lần dưới dạng giá trị cụ thể, không phải biểu thức tham chiếu biến.

Bật MagicDNS và HTTPS Certificates, rồi cấp chứng chỉ vào đúng thư mục bền vững (có thể cần `sudo` tùy quyền Tailscale):

```bash
TS_HOST=abc.example.ts.net  # thay bằng tên DNS thực tế, khớp TAILSCALE_HOSTNAME
if [ ! -e "$DEPLOY_DIR/certs/server.crt" ] && [ ! -e "$DEPLOY_DIR/certs/server.key" ]; then
  (umask 077; tailscale cert --cert-file "$DEPLOY_DIR/certs/server.crt" \
    --key-file "$DEPLOY_DIR/certs/server.key" "$TS_HOST")
else
  printf 'Chứng chỉ hoặc private key đã tồn tại; không ghi đè.\n' >&2
fi
```

Kiểm tra hai file tồn tại và runner có thể đọc chúng. Không đưa `.env`, chứng chỉ riêng tư hay khóa vào Git hoặc artifact. Có thể đặt `compose.override.yaml` tại đây để cấu hình bổ sung; override được chụp cùng cấu hình từng bản, nhưng image ứng dụng và đường dẫn cert được overlay triển khai áp dụng sau cùng. Kiểm tra override cẩn thận vì nó được chạy với quyền Docker.

**2. Đăng ký runner.** Trong repository GitHub, mở **Settings → Actions → Runners → New self-hosted runner**, chọn Linux x64 và làm theo các lệnh GitHub cung cấp trên server. Token đăng ký là thông tin nhạy cảm, không đưa vào repository hay log công khai. Khi cấu hình, thêm label `ocr-deploy`; giữ các label mặc định `self-hosted`, `linux`, `x64`. Cài và chạy runner như service theo hướng dẫn của GitHub, rồi xác nhận trạng thái **Idle** trong trang Runners. Tài khoản service cần truy cập Docker, mạng GitHub và thư mục bền vững. Runner cần `gh` trong PATH; workflow tự cung cấp token cho `gh`, không cần lưu token GitHub cá nhân trên server.

**3. Cấu hình repository và deploy.** Tại **Settings → Secrets and variables → Actions → Variables**, tạo repository variable `DEPLOY_DIR` với đúng đường dẫn tuyệt đối đã chọn trên server. Bật Actions nếu bị tắt. Đưa workflow và mã cần deploy lên nhánh `main` của repository; mỗi push `main` sau đó kích hoạt CI và deploy khi CI thành công. Nếu đã chạy bản thủ công, dừng bản đó bằng `docker compose down` trong đúng checkout trước khi deploy tự động để giải phóng cổng 443; thao tác này làm gián đoạn phiên hiện tại.

Trong tab **Actions**, mở workflow **CI and deploy** để kiểm tra job `ci` rồi `deploy`. Job deploy chỉ chạy với push `main`, không chạy với pull request. Lần đầu không có bản khỏe trước đó để rollback. Kiểm tra `https://<TAILSCALE_HOSTNAME>/ocr/` và `/ocr/_stcore/health` từ một thiết bị được phép trong tailnet.

Deploy được tuần tự hóa; workflow bỏ qua commit đã cũ khi kiểm tra `main`, nhưng push mới vẫn có thể xảy ra ngay sau lần kiểm tra. Script lưu cấu hình tại `releases/<commit>` và metadata bản khỏe tại `current.json`; không xóa `.env`, cert hay override. Nó xác thực HTTPS qua Nginx bằng CA hệ thống và tên DNS đã cấu hình, kiểm tra health và image đang chạy. Nếu áp dụng hoặc health thất bại, script thử khôi phục bản khỏe trước đó và workflow vẫn báo lỗi. Lần đầu không có bản để khôi phục; rollback cũng có thể thất bại nếu image cũ bị xóa hoặc Docker/cấu hình hỏng. Không xóa image cũ khi còn cần rollback. Snapshot theo commit không bị ghi đè, vì vậy chạy lại cùng commit sẽ bị từ chối. Xem log workflow và log Docker trên máy đích khi lỗi; log có thể chứa thông tin nhạy cảm. Restart container làm mất trạng thái phiên Streamlit.

Cấu hình GitHub, đăng ký runner và cấp quyền truy cập máy đích phải được thực hiện riêng; kiểm thử giả lập không chứng minh deploy thực tế hoặc HTTPS qua Tailscale hoạt động.

## Kiểm thử

```bash
uv run pytest -q
uv run pytest tests/test_ocr.py::test_recognize_sends_image_and_preserves_vietnamese -q
uv run ruff check .
```

System prompt yêu cầu Markdown dạng bảng có hàng tiêu đề và hàng phân cách, không bọc trong khối mã, để hiển thị bằng `st.markdown`. Đây là hướng dẫn cho model, không phải kiểm tra cú pháp hay bảo đảm model luôn tuân thủ. Unit test dùng ảnh tổng hợp và giả lập client API; không gửi request mạng và không đo chất lượng OCR.
