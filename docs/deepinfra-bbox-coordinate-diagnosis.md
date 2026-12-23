# Chẩn đoán hệ tọa độ bbox của DeepInfra/Qwen3-VL

## Bối cảnh

Output OCR của `Qwen/Qwen3-VL-30B-A3B-Instruct` trả về:

```json
"pages": [{"width": 980, "height": 980}]
```

Trong khi ảnh được annotate có kích thước `2344 × 2380`. Script `draw_bboxes.py` trước đó vẽ trực tiếp các bbox JSON lên ảnh mà không chuyển đổi hệ tọa độ, khiến bbox bị dồn về vùng trên/trái và lệch khỏi nội dung.

## Kết luận

Có hai vấn đề độc lập:

1. **Renderer sai chắc chắn**: bbox trong JSON được dùng trực tiếp như pixel tọa độ của ảnh hiển thị, dù `pages.width/height` khác kích thước ảnh.
2. **Output model không đáng tin là tọa độ pixel ảnh gốc**: ảnh nguồn không vuông nhưng model trả page `980 × 980`; kích thước này không phải kích thước ảnh gốc và không đủ bằng chứng để kết luận đó là raster sau resize thực tế.

Vì vậy không thể mặc định bbox hiện tại là pixel coordinates của ảnh gốc.

## Scale tạm thời khi render

Nếu chấp nhận `pages.width/height` là coordinate canvas mà model đã sử dụng, renderer có thể chuyển đổi theo từng trục:

```text
scale_x = image_width / pages.width
scale_y = image_height / pages.height
x' = x * scale_x
y' = y * scale_y
```

Với ảnh `2344 × 2380` và page `980 × 980`:

```text
scale_x ≈ 2.392
scale_y ≈ 2.429
```

Phải dùng hai hệ số riêng, không dùng một hệ số chung. Tuy nhiên đây chỉ là workaround hiển thị; nó không chứng minh bbox gốc là chính xác, đặc biệt vì scale này làm thay đổi aspect ratio.

## Resize của DeepInfra/Qwen

- Request trong `crates/ocr-cli/src/deepinfra.rs` gửi nguyên bytes ảnh dưới dạng data URL; client không resize ảnh và không truyền tham số kích thước.
- DeepInfra vision docs cho biết provider tự động rescale ảnh theo resolution được hỗ trợ.
- Qwen3-VL processor có quy tắc resize theo giới hạn pixel và căn chỉnh kích thước, thường cố gắng giữ aspect ratio.
- Tài liệu chính thức không cung cấp contract đủ rõ rằng bbox do model trả về luôn được map ngược về pixel ảnh gốc.
- Một số issue của Qwen đề cập bbox theo ảnh sau resize hoặc tọa độ tương đối `0–1000`, nhưng đây là thảo luận không chính thức và không thống nhất.

Do đó resize là cơ chế có thể góp phần gây sai coordinate frame, nhưng chưa thể chứng minh `980 × 980` chính là kích thước resize mà DeepInfra/Qwen đã dùng. Khả năng model tự ước lượng hoặc hallucinate coordinate canvas cũng vẫn có.

## Đánh giá ảnh annotated

Các bbox trong output bám tương đối vào cấu trúc bảng nhưng bị thu nhỏ/lệch so với ảnh hiển thị. Điều này phù hợp với coordinate-space mismatch. Không đủ bằng chứng để quy toàn bộ lỗi cho DeepInfra resize; cần tách riêng lỗi renderer và lỗi model contract.

Sau khi thử scale bbox theo `pages.width/height` trong JSON, kết quả hiển thị hợp lý hơn rõ rệt. Vì vậy, trong phạm vi dữ liệu hiện tại, có thể ghi nhận kết luận vận hành sau:

- Renderer phải scale từng trục từ coordinate canvas của JSON về kích thước ảnh hiển thị.
- Phần chênh lệch còn lại có khả năng đến từ việc ảnh được chụp nghiêng so với mặt phẳng vuông góc (góc nhìn chính diện).
- Một giả thuyết phù hợp là model đã thực hiện một phép chiếu/hiệu chỉnh phối cảnh nội bộ để đọc cấu trúc tài liệu tốt hơn, rồi trả bbox trong hệ tọa độ sau phép chiếu đó. Đây là giả thuyết giải thích hành vi quan sát được, không phải contract chính thức của DeepInfra/Qwen; không nên dùng nó để suy ra một phép homography chính xác nếu chưa có điểm mốc hoặc phép thử tổng hợp.

## Vấn đề độc lập: ô trống bị điền từ ô lân cận

Việc một dòng có ít nhất một cell chứa dữ liệu không có nghĩa là các cell còn lại của dòng đó cũng phải chứa dữ liệu. Ví dụ, dòng hàng hóa có thể có tên hàng nhưng bỏ trống số lượng, đơn giá hoặc thành tiền; các ô đó phải là `null`, không được sao chép hoặc suy luận từ dòng kế bên, cột kế bên hay mẫu chứng từ.

Cần giữ ba trạng thái khác nhau:

1. **Ô có text đọc được**: trả wrapper có `value`, `confidence` và `bbox` của chính ô đó.
2. **Ô có vùng/bằng chứng nhưng không đọc được**: giữ hình học của ô, trả `value: null` và confidence dưới ngưỡng quy định.
3. **Ô trống thật sự**: giữ cell nếu row đó được giữ để tái tạo layout, nhưng trả `value: null`; không tạo wrapper giả và không mượn bbox/value của ô khác.

`null` ở đây không có nghĩa là model chưa quét ảnh. Nó có nghĩa là model đã kiểm tra đúng vùng cell nhưng không có dữ liệu đọc được hoặc không có dữ liệu hiện diện.

### Các giải pháp khả thi

#### 1. Siết prompt bằng quy tắc đối chiếu trực tiếp với ảnh

Bổ sung các quy tắc cụ thể, ngắn và lặp lại ngay tại phần table extraction:

- Mỗi cell là một vùng độc lập. Chỉ điền `value` khi text thực sự nằm trong bbox của cell đó.
- Không copy value, confidence hoặc bbox từ cell ở hàng/cột khác.
- Không dùng tiêu đề cột, giá trị của hàng trước/sau hoặc quy luật nghiệp vụ để điền cell đang trống.
- Nếu row có dữ liệu nhưng một cell không có text, cell đó vẫn phải xuất hiện với `value: null`.
- Trước khi trả JSON, kiểm tra từng cell: value phải có bằng chứng hình ảnh nằm trong chính bbox của cell.

Ưu điểm là thay đổi nhỏ và phù hợp với pipeline hiện tại. Nhược điểm là prompt không thể bảo đảm tuyệt đối hành vi của model; model vẫn có thể suy luận khi ảnh mờ hoặc bảng bị nghiêng.

#### 2. Dùng few-shot phản ví dụ cho các dòng thiếu từng phần

Thêm một ví dụ có cùng một dòng với dữ liệu không đồng đều, chẳng hạn:

```json
{"row_index":2,"cells":[
  {"column_index":0,"value":{"value":"3","confidence":0.99,"bbox":[...]},"bbox":[...]},
  {"column_index":1,"value":{"value":"Bút bi","confidence":0.95,"bbox":[...]},"bbox":[...]},
  {"column_index":2,"value":null,"bbox":[...]},
  {"column_index":3,"value":null,"bbox":[...]}
]}
```

Cần ghi rõ đây là một dòng hợp lệ: row có dữ liệu nhưng cell 2 và 3 trống, không được lấy dữ liệu từ dòng lân cận. Phản ví dụ này thường hiệu quả hơn một câu phủ định chung, nhưng vẫn phụ thuộc model.

#### 3. Tách nhận diện layout khỏi nhận diện text

Thực hiện hai bước:

1. Xác định bảng, row, column, cell và bbox.
2. Với từng cell đã xác định, chỉ OCR text bên trong vùng đó; vùng không có text trả `null`.

Cách này giảm cơ hội model dùng ngữ cảnh toàn bảng để điền thiếu. Đổi lại cần thêm request hoặc thêm bước xử lý, và phải thống nhất bbox sau phép chiếu giữa hai bước.

#### 4. Hậu kiểm bằng bbox và vùng ảnh

Sau khi nhận JSON, kiểm tra từng wrapper có value:

- bbox của value phải nằm trong bbox của cell tương ứng;
- bbox không được lấy từ cell khác;
- text/bbox không được vượt sang vùng cell lân cận;
- nếu cell không có wrapper hoặc value là null thì không được tự động kế thừa giá trị.

Khi có OCR engine cục bộ, có thể crop từng cell và chạy OCR độc lập để xác nhận. Nếu không có bằng chứng trực tiếp, hậu kiểm nên chuyển value về `null` thay vì cố đoán. Đây là lớp bảo vệ đáng tin cậy hơn prompt, nhưng cần xử lý trường hợp bbox bị lệch do phối cảnh.

#### 5. Thay đổi contract để biểu diễn rõ lý do null

Nếu nghiệp vụ cần phân biệt “trống thật”, “không đọc được” và “không có bằng chứng”, có thể thay `value: null` đơn thuần bằng một trường trạng thái, ví dụ `status: "empty" | "unreadable" | "present"`. Tuy nhiên đây là thay đổi schema và kéo theo thay đổi validator, exporter và dữ liệu đã lưu. Không nên thêm nếu chỉ cần ngăn việc điền từ ô lân cận.

### Đề xuất ưu tiên

Nên áp dụng theo thứ tự:

1. Sửa prompt và thêm few-shot phản ví dụ cho dòng có một số cell trống.
2. Giữ validator như một hàng rào: cell null vẫn hợp lệ trong row có content; không tự động lấp cell thiếu.
3. Thêm hậu kiểm bbox/value nếu còn gặp trường hợp model sao chép dữ liệu.
4. Chỉ đổi schema sang trạng thái chi tiết khi sản phẩm thực sự cần phân biệt các loại null.

Không nên giải quyết bằng cách suy ra giá trị từ hàng trước/sau hoặc bằng cách xem dữ liệu của cả dòng là bằng chứng cho mọi cell. Quy tắc an toàn là: **không có bằng chứng trực tiếp trong vùng cell thì để `null`**.

## Cách xác minh dứt điểm

Dùng ảnh tổng hợp có marker ở các vị trí pixel đã biết, gửi qua đúng DeepInfra endpoint, rồi so sánh bbox trả về với bốn giả thuyết:

- tọa độ pixel ảnh gốc;
- tọa độ ảnh sau resize giữ aspect ratio;
- tọa độ normalized `0–1000`;
- tọa độ canvas vuông `980 × 980`.

Chỉ sau phép thử này mới có thể xác định coordinate mapping đáng tin cậy.

## Quy tắc cần giữ

- Không coi `pages.width/height` là đúng chỉ vì validator chấp nhận số dương.
- Không vẽ bbox trực tiếp lên ảnh có kích thước khác page dimensions.
- Không sửa bằng một hệ số chung nếu width/height có tỷ lệ khác nhau.
- Cần kiểm tra và ghi nhận coordinate space trước khi đưa bbox vào renderer hoặc Excel exporter.
