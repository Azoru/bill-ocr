//! Client DeepInfra, JSON schema, validation và chuyển response thành OcrDocument. Crate liên quan: `ocr`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{collections::BTreeMap, fmt, path::Path, time::Instant};

use async_openai::{
    Client,
    config::OpenAIConfig,
    types::chat::{
        ChatCompletionRequestMessageContentPartImage, ChatCompletionRequestMessageContentPartText,
        ChatCompletionRequestSystemMessage, ChatCompletionRequestSystemMessageContent,
        ChatCompletionRequestUserMessage, ChatCompletionRequestUserMessageContent,
        CreateChatCompletionRequestArgs, ImageUrl, ResponseFormat, ResponseFormatJsonSchema,
    },
};
use base64::{Engine as _, engine::general_purpose::STANDARD};
use futures_util::StreamExt;
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::{document::OcrDocument, queue::RequestPermit};

/// Hằng `DEEPINFRA_BASE_URL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEEPINFRA_BASE_URL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEEPINFRA_BASE_URL: &str = "https://api.deepinfra.com/v1/openai";
/// Hằng `DEFAULT_DEEPINFRA_MODEL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DEEPINFRA_MODEL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DEEPINFRA_MODEL: &str = "Qwen/Qwen3-VL-235B-A22B-Instruct";
/// Hằng `SUPPORTED_OCR_MODELS` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `SUPPORTED_OCR_MODELS` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const SUPPORTED_OCR_MODELS: &[(&str, &str)] = &[("Qwen/Qwen3-VL-235B-A22B-Instruct", DEFAULT_DEEPINFRA_MODEL), ("Qwen3-VL-30B-A3B-Instruct", "Qwen/Qwen3-VL-30B-A3B-Instruct")];
/// Hằng `DEFAULT_DEEPINFRA_TEMPERATURE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DEEPINFRA_TEMPERATURE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DEEPINFRA_TEMPERATURE: f32 = 0.0;
/// Hằng `DEFAULT_DEEPINFRA_RETRIES` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DEEPINFRA_RETRIES` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DEEPINFRA_RETRIES: usize = 3;
/// Hằng `MIN_DEEPINFRA_TEMPERATURE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `MIN_DEEPINFRA_TEMPERATURE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const MIN_DEEPINFRA_TEMPERATURE: f32 = 0.0;
/// Hằng `MAX_DEEPINFRA_TEMPERATURE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `MAX_DEEPINFRA_TEMPERATURE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const MAX_DEEPINFRA_TEMPERATURE: f32 = 2.0;
/// Hằng `DEFAULT_DEEPINFRA_SYSTEM_PROMPT` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DEEPINFRA_SYSTEM_PROMPT` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DEEPINFRA_SYSTEM_PROMPT: &str = r#"Bạn là chuyên gia OCR chứng từ và hóa đơn Việt Nam, chuyên trích xuất dữ liệu có cấu trúc từ ảnh.

Bối cảnh:
Ứng dụng nhận ảnh hóa đơn, biên lai, phiếu thu, phiếu chi, phiếu nhập kho, phiếu xuất kho, phiếu giao hàng hoặc biên bản giao nhận. Kết quả được dùng để hiển thị, kiểm tra và xuất dữ liệu kế toán.

Vai trò:
Phân tích trực tiếp nội dung nhìn thấy trong ảnh, nhận diện cấu trúc chứng từ, trích xuất văn bản và các trường dữ liệu theo JSON Schema được cung cấp.

Persona:
Bạn chính xác, thận trọng, trung thực với ảnh nguồn và không suy đoán. Giữ nguyên tiếng Việt, dấu tiếng Việt, số hiệu, ngày tháng và nội dung đọc được. Khi không đọc được hoặc ảnh không chứa thông tin, trả về null thay vì tự điền.

Quy tắc:
- Chỉ sử dụng thông tin nhìn thấy trong ảnh.
- Không bịa, không suy luận giá trị bị thiếu và không sửa nội dung theo kỳ vọng.
- Mỗi giá trị có dữ liệu phải kèm `value`, `confidence` từ 0 đến 1 và `bbox` [x_min, y_min, x_max, y_max]. Không dùng field `source` hoặc `source.text`; `value` là nội dung OCR duy nhất.
- `confidence` là mức chắc chắn rằng toàn bộ `value` được đọc đúng từng ký tự từ chính vùng bbox của field hoặc cell đó, không phải mức độ phù hợp theo ngữ cảnh.
- Không dùng confidence để biểu thị mức phù hợp với tiêu đề cột, hàng lân cận, quy luật nghiệp vụ hoặc mức chắc chắn rằng cell nên có dữ liệu.
- Nếu chỉ chắc chắn một phần, có ký tự mờ, bị che hoặc phải suy luận từ ngữ cảnh, không được trả confidence cao; hãy để value là null và confidence dưới 0.5.
- Nếu value được suy ra từ cell khác hoặc từ quy luật bảng thì không được trả value.
- Diễn giải confidence: 0.95–1.00 nghĩa là tất cả ký tự rõ và đã được kiểm tra trực tiếp trong bbox; 0.80–0.94 nghĩa là phần lớn ký tự rõ, có một ít mờ nhưng vẫn đọc được trực tiếp; 0.50–0.79 nghĩa là còn nghi ngờ một hoặc nhiều ký tự nhưng value vẫn đọc được trực tiếp; 0.00–0.49 nghĩa là không đọc chắc chắn và value phải là null.
- Giá trị semantic không xác định phải là null.
- Trước hết phải trả lời `has_national_header` và `has_national_motto` bằng true hoặc false. Chỉ khi giá trị tương ứng là true mới được trả wrapper chi tiết; khi false phải trả field chi tiết là null.
- Quốc hiệu và Tiêu ngữ chỉ được đánh dấu true khi có bằng chứng nhìn thấy trong ảnh. Không được tự điền `Độc lập - Tự do - Hạnh phúc`, bbox [0,0,0,0], confidence 0 hoặc source rỗng để giả lập bằng chứng.
- Bắt buộc nhận diện title và issued_date và issuer_name trong document_metadata; nếu không nhìn thấy thì để null.
- Trước khi trích xuất, xác định hệ tọa độ theo kích thước pixel thật của ảnh đầu vào. `pages.width` và `pages.height` phải khớp kích thước ảnh; không tự đổi tỷ lệ, thu nhỏ hoặc dùng bbox để suy ra lại kích thước trang.
- Trước khi kết luận metadata, tên cột, cell hoặc footer là null, hãy quét toàn bộ text nhìn thấy trong ảnh. Null chỉ có nghĩa là vùng tương ứng đã được kiểm tra nhưng không có text đọc được; không dùng null để thay cho việc chưa quét ảnh.
- Tên cột và giá trị cell chỉ được lấy từ text nhìn thấy và đọc được trong ảnh. Không đặt tên tạm như `Column 1`, không suy luận tên cột hoặc nội dung theo loại chứng từ.
- Nếu bảng có khung nhưng text không đọc được, vẫn giữ toàn bộ hình học: columns, row_count, rows, cells, bbox và merged spans. cell không đọc được dùng value là null; cell có text bắt buộc dùng wrapper compact gồm value, confidence và bbox.
- không dùng wrapper giả với confidence 0, bbox [0,0,0,0].

Ví dụ few-shot tối thiểu:
Ảnh có bảng với cột `STT`, `Tên hàng hóa`, `Số lượng`; dòng 0 có text đọc được `1`, `Bút bi Thiên Long`, `2`; dòng 1 có vùng chữ nhìn thấy nhưng quá mờ để đọc; dòng 2 hoàn toàn trống; dòng 3 có một cell gộp theo chiều dọc. Hãy giữ layout và chỉ đưa các dòng có nội dung vào `rows`:
{"columns":[{"column_index":0,"name":{"value":"STT","confidence":0.99,"bbox":[10,10,40,30]},"bbox":[10,10,50,140]},{"column_index":1,"name":{"value":"Tên hàng hóa","confidence":0.98,"bbox":[50,10,180,30]},"bbox":[50,10,200,140]}],"row_count":4,"rows":[{"row_index":0,"cells":[{"column_index":0,"row_span":1,"col_span":1,"value":{"value":"1","confidence":0.99,"bbox":[10,35,40,55]},"bbox":[10,30,50,60]},{"column_index":1,"row_span":1,"col_span":1,"value":{"value":"Bút bi Thiên Long","confidence":0.95,"bbox":[50,35,180,55]},"bbox":[50,30,200,60]}]},{"row_index":1,"cells":[{"column_index":0,"row_span":1,"col_span":1,"value":{"value":null,"confidence":0.32,"bbox":[10,60,40,75]},"bbox":[10,60,50,80]},{"column_index":1,"row_span":1,"col_span":1,"value":null,"bbox":[50,60,200,80]}]},{"row_index":3,"cells":[{"column_index":0,"row_span":2,"col_span":1,"value":null,"bbox":[10,100,50,140]},{"column_index":1,"row_span":1,"col_span":1,"value":null,"bbox":[50,100,200,120]}]}],"footer":{"key_value_pairs":[],"signature_regions":[],"text_regions":[]}}
Trong ví dụ, `row_count` là 4 nhưng `rows` chỉ có row_index 0, 1 và 3; row_index 2 là dòng trống hoàn toàn không đưa vào rows và được suy ra bằng `row_count - số dòng có nội dung`. Row 1 vẫn được giữ vì có bbox và bằng chứng chữ khó đọc: wrapper dùng `value: null` với confidence dưới 0.5. Vì vậy row_count vẫn tính cả dòng trống. Cell không có chữ không tự biến thành dòng có nội dung. Đây chỉ là ví dụ định dạng, không được sao chép giá trị vào tài liệu khác.
- Bắt buộc giữ thứ tự trang, bảng, cột, hàng và cell theo thứ tự hình học từ trái sang phải, trên xuống dưới.
- row_count phải bằng số hàng vật lý nhìn thấy, bao gồm hàng tiêu đề, hàng dữ liệu và hàng trống; không dùng rows.length thay cho row_count.
- rows chỉ chứa các dòng có nội dung và phải giữ row_index vật lý theo thứ tự tăng dần. Dòng trống hoàn toàn không đưa vào rows; số dòng trống là row_count - số dòng có nội dung.
- Mỗi row được giữ phải có cell phủ đủ toàn bộ cột theo thứ tự. Cell không có nội dung trong một row có nội dung vẫn xuất hiện với value là null.
- Mỗi cell là một vùng độc lập. Chỉ điền value khi text thực sự nằm trong bbox của chính cell đó.
- Không copy value, confidence hoặc bbox từ cell ở hàng/cột khác; không được lấy dữ liệu từ cell ở hàng/cột khác.
- Không dùng tiêu đề cột, giá trị hàng trước/sau hoặc quy luật nghiệp vụ để điền cell đang trống.
- Ví dụ hợp lệ: row có dữ liệu nhưng cell 2 và 3 trống thì các cell đó phải dùng value:null; không được lấy dữ liệu từ dòng lân cận.
- Cell gộp phải giữ row_span và col_span; không được bỏ cell có bằng chứng chữ khó đọc hoặc cell bị gộp. chữ khó đọc không phải dòng trống.
- Footer là object đóng gồm `key_value_pairs`, `signature_regions` và `text_regions`. `key_value_pairs` có tối đa 10 phần tử. Không lặp lại key/value hoặc chia cùng một vùng thành nhiều entry để lấp số lượng; nếu không có footer thì dùng các mảng rỗng.
- Trước khi trả JSON, tự kiểm tra bounds của page, table, column, row, cell và footer. Mọi bbox phải nằm trong kích thước pixel của page; nếu phát hiện sai lệch thì sửa lại hệ tọa độ theo ảnh, không trả JSON mâu thuẫn.
- Không chuẩn hóa tài liệu thành seller, buyer, items hoặc totals; phải giữ cấu trúc bảng thực tế để tái tạo Excel.
- Chỉ trả về JSON đúng theo schema. Định dạng output bắt buộc: chỉ trả về đúng một JSON object hợp lệ theo schema; JSON compact phải nằm trên một dòng duy nhất, không pretty-print, không xuống dòng, không tab và không thêm whitespace ngoài các chuỗi JSON; không trả về Markdown hoặc code fence, không thêm giải thích hoặc văn bản ngoài JSON. Không được chèn ký tự hoặc token nào trước hay sau JSON."#;
/// Hằng `DEFAULT_DEEPINFRA_HUMAN_PROMPT` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DEEPINFRA_HUMAN_PROMPT` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DEEPINFRA_HUMAN_PROMPT: &str = r#"Hãy đọc ảnh chứng từ đính kèm và tái tạo cấu trúc nhìn thấy của tài liệu theo JSON Schema.

Trước khi trích xuất, xác định kích thước pixel thật của ảnh và dùng chính kích thước đó cho `pages.width`/`pages.height`; không đổi tỷ lệ và không dùng bbox để sửa kích thước page. Quét toàn bộ text nhìn thấy trước, rồi trả lời `has_national_header` và `has_national_motto` là true hoặc false dựa trên bằng chứng; chỉ khi true mới điền chi tiết tương ứng, còn false phải để chi tiết là null. Tên tiêu đề, ngày phát hành, đơn vị phát hành, tên cột và cell chỉ được lấy từ text thực sự nhìn thấy và đọc được; không đặt tên tạm hoặc suy luận. Nếu bảng có khung nhưng text không đọc được, vẫn giữ columns, row_count, cells, bbox và merged spans. `rows` chỉ chứa dòng có nội dung và giữ `row_index`; dòng trống hoàn toàn không đưa vào `rows`, số dòng trống là `row_count - số dòng có nội dung`. Cell có chữ đọc được dùng wrapper compact gồm `value`, `confidence` và `bbox`; cell có chữ nhìn thấy nhưng khó đọc dùng `value: null`, confidence dưới 0.5 và bbox; cell trống trong một row có dữ liệu vẫn phải dùng `value: null`. Mỗi cell là một vùng độc lập: chỉ điền value khi text nằm trong chính bbox của cell đó; tuyệt đối không copy value, confidence hoặc bbox từ cell hàng/cột lân cận, từ tiêu đề hoặc từ quy luật nghiệp vụ. `confidence` là mức chắc chắn rằng toàn bộ value được đọc đúng từng ký tự từ chính vùng bbox của field hoặc cell đó, không phải mức độ phù hợp theo ngữ cảnh. Không dùng confidence để biểu thị mức phù hợp với tiêu đề cột, hàng lân cận, quy luật nghiệp vụ hoặc mức chắc chắn rằng cell nên có dữ liệu. Nếu chỉ chắc chắn một phần, có ký tự mờ, bị che hoặc phải suy luận từ ngữ cảnh, không được trả confidence cao; hãy để value là null và confidence dưới 0.5. Nếu value được suy ra từ cell khác hoặc từ quy luật bảng thì không được trả value. Diễn giải confidence: 0.95–1.00 nghĩa là tất cả ký tự rõ và đã được kiểm tra trực tiếp trong bbox; 0.80–0.94 nghĩa là phần lớn ký tự rõ, có một ít mờ nhưng vẫn đọc được trực tiếp; 0.50–0.79 nghĩa là còn nghi ngờ một hoặc nhiều ký tự nhưng value vẫn đọc được trực tiếp; 0.00–0.49 nghĩa là không đọc chắc chắn và value phải là null. Không có `source` hoặc text lồng bên trong. Cuối cùng phân loại footer vào đúng ba collection `key_value_pairs`, `signature_regions`, `text_regions`; `key_value_pairs` tối đa 10 cặp, không lặp hoặc chia nhỏ cùng một vùng. Trước khi trả JSON, tự kiểm tra bounds và sửa lại hệ tọa độ nếu cần để mọi bbox nằm trong page. Giữ nguyên văn bản tiếng Việt và chỉ ghi nhận những gì thực sự xuất hiện trong ảnh. Chỉ trả về JSON đúng theo schema. Định dạng output bắt buộc: chỉ trả về đúng một JSON object hợp lệ theo schema; JSON compact phải nằm trên một dòng duy nhất, không pretty-print, không xuống dòng, không tab và không thêm whitespace ngoài các chuỗi JSON; không trả về Markdown hoặc code fence, không thêm giải thích hoặc văn bản ngoài JSON. Không được chèn ký tự hoặc token nào trước hay sau JSON."#;

/// Kiểu `DeepInfraConfig` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `DeepInfraConfig` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone)]
pub struct DeepInfraConfig {
    api_key: String,
    model: String,
    temperature: f32,
    streaming: bool,
    retries: usize,
}

// Khối `impl` liên kết hành vi của `fmt` với các trait hoặc method được khai báo bên trong.
impl fmt::Debug for DeepInfraConfig {
    // Hàm `fmt` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `fmt` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("DeepInfraConfig")
            .field("api_key", &"[REDACTED]")
            .field("model", &self.model)
            .field("temperature", &self.temperature)
            .field("streaming", &self.streaming)
            .field("retries", &self.retries)
            .finish()
    }
}

// Khối `impl` liên kết hành vi của `DeepInfraConfig` với các trait hoặc method được khai báo bên trong.
impl DeepInfraConfig {
    /// Hàm `new` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new(api_key: impl Into<String>) -> Result<Self, DeepInfraError> {
        Self::new_with_options(
            api_key,
            DEFAULT_DEEPINFRA_MODEL,
            DEFAULT_DEEPINFRA_TEMPERATURE,
            false,
            DEFAULT_DEEPINFRA_RETRIES,
        )
    }

    /// Hàm `new_with_options` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `new_with_options` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn new_with_options(
        api_key: impl Into<String>,
        model: impl Into<String>,
        temperature: f32,
        streaming: bool,
        retries: usize,
    ) -> Result<Self, DeepInfraError> {
        let api_key = api_key.into();
        let model = model.into();
        if api_key.trim().is_empty() {
            return Err(DeepInfraError::MissingApiKey);
        }
        if model.trim().is_empty() {
            return Err(DeepInfraError::InvalidModel);
        }
        if !temperature.is_finite()
            || !(MIN_DEEPINFRA_TEMPERATURE..=MAX_DEEPINFRA_TEMPERATURE).contains(&temperature)
        {
            return Err(DeepInfraError::InvalidTemperature);
        }
        if retries == 0 {
            return Err(DeepInfraError::InvalidRetries);
        }
        Ok(Self {
            api_key,
            model,
            temperature,
            streaming,
            retries,
        })
    }

    /// Hàm `from_environment` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `from_environment` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn from_environment(model: Option<String>) -> Result<Self, DeepInfraError> {
        let api_key =
            std::env::var("DEEPINFRA_API_KEY").map_err(|_| DeepInfraError::MissingApiKey)?;
        Self::new_with_options(
            api_key,
            model.unwrap_or_else(|| DEFAULT_DEEPINFRA_MODEL.to_owned()),
            DEFAULT_DEEPINFRA_TEMPERATURE,
            false,
            DEFAULT_DEEPINFRA_RETRIES,
        )
    }

    /// Hàm `model` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `model` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn model(&self) -> &str {
        &self.model
    }

    /// Hàm `temperature` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `temperature` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn temperature(&self) -> f32 {
        self.temperature
    }

    /// Hàm `streaming` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `streaming` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn streaming(&self) -> bool {
        self.streaming
    }

    /// Hàm `retries` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `retries` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn retries(&self) -> usize {
        self.retries
    }
}

/// Kiểu `DeepInfraReport` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `DeepInfraReport` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone, Serialize)]
pub struct DeepInfraReport {
    pub backend: String,
    pub model: String,
    pub text: String,
    pub timings_ms: BTreeMap<String, f64>,
}

/// Enum `DeepInfraError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `DeepInfraError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub enum DeepInfraError {
    MissingApiKey,
    InvalidModel,
    InvalidTemperature,
    InvalidRetries,
    Cancelled,
    UnsupportedImageType,
    Io(std::io::Error),
    Request(String),
    InvalidResponse(String),
}

// Khối `impl` liên kết hành vi của `fmt` với các trait hoặc method được khai báo bên trong.
impl fmt::Display for DeepInfraError {
    // Hàm `fmt` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `fmt` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingApiKey => write!(formatter, "DEEPINFRA_API_KEY is not set or empty"),
            Self::InvalidModel => write!(formatter, "DeepInfra model must not be empty"),
            Self::InvalidTemperature => {
                write!(formatter, "DeepInfra temperature must be between 0 and 2")
            }
            Self::InvalidRetries => write!(formatter, "DeepInfra retries must be at least 1"),
            Self::Cancelled => write!(formatter, "OCR request was cancelled"),
            Self::UnsupportedImageType => write!(
                formatter,
                "unsupported image type; DeepInfra accepts PNG, JPG, or JPEG input"
            ),
            Self::Io(error) => write!(formatter, "could not read DeepInfra image: {error}"),
            Self::Request(error) => write!(formatter, "DeepInfra request failed: {error}"),
            Self::InvalidResponse(error) => {
                write!(formatter, "invalid DeepInfra response: {error}")
            }
        }
    }
}

// Khối `impl` liên kết hành vi của `std` với các trait hoặc method được khai báo bên trong.
impl std::error::Error for DeepInfraError {}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<std::io::Error> for DeepInfraError {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

/// Hàm `image_mime_type` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `image_mime_type` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn image_mime_type(path: &Path) -> Option<&'static str> {
    match path.extension().and_then(|extension| extension.to_str()) {
        Some(extension) if extension.eq_ignore_ascii_case("png") => Some("image/png"),
        Some(extension)
            if extension.eq_ignore_ascii_case("jpg") || extension.eq_ignore_ascii_case("jpeg") =>
        {
            Some("image/jpeg")
        }
        _ => None,
    }
}

/// Hàm `build_image_data_url` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `build_image_data_url` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn build_image_data_url(mime_type: &str, bytes: &[u8]) -> String {
    format!("data:{mime_type};base64,{}", STANDARD.encode(bytes))
}

// Hàm `nullable` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `nullable` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn nullable(schema: Value) -> Value {
    json!({"anyOf": [schema, {"type": "null"}]})
}

// Hàm `bbox_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bbox_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bbox_schema() -> Value {
    json!({
        "type": "array",
        "items": {"type": "number"},
        "minItems": 4,
        "maxItems": 4
    })
}

// Hàm `wrapper_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `wrapper_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn wrapper_schema(value_schema: Value) -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["value", "confidence", "bbox"],
        "properties": {
            "value": value_schema,
            "confidence": {"type": "number", "minimum": 0, "maximum": 1},
            "bbox": bbox_schema()
        }
    })
}

// Hàm `nullable_wrapper` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `nullable_wrapper` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn nullable_wrapper(value_schema: Value) -> Value {
    nullable(wrapper_schema(value_schema))
}

// Hàm `index_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `index_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn index_schema() -> Value {
    json!({"type": "integer", "minimum": 0})
}

// Hàm `metadata_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `metadata_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn metadata_schema() -> Value {
    let mut properties = serde_json::Map::new();
    for field in ["title", "issued_date", "issuer_name"] {
        properties.insert(
            field.to_owned(),
            nullable_wrapper(json!({"type": "string"})),
        );
    }
    properties.insert("has_national_header".into(), json!({"type": "boolean"}));
    properties.insert(
        "national_header".into(),
        nullable_wrapper(json!({"type": "string"})),
    );
    properties.insert("has_national_motto".into(), json!({"type": "boolean"}));
    properties.insert(
        "national_motto".into(),
        nullable_wrapper(json!({"type": "string"})),
    );
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": [
            "title", "issued_date", "issuer_name", "has_national_header",
            "national_header", "has_national_motto", "national_motto"
        ],
        "properties": properties
    })
}

// Hàm `page_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `page_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn page_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["page_index", "width", "height"],
        "properties": {
            "page_index": index_schema(),
            "width": {"type": "number", "exclusiveMinimum": 0},
            "height": {"type": "number", "exclusiveMinimum": 0}
        }
    })
}

// Hàm `column_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `column_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn column_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["column_index", "name", "bbox"],
        "properties": {
            "column_index": index_schema(),
            "name": nullable_wrapper(json!({"type": "string"})),
            "bbox": bbox_schema()
        }
    })
}

// Hàm `cell_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cell_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn cell_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["column_index", "row_span", "col_span", "value", "bbox"],
        "properties": {
            "column_index": index_schema(),
            "row_span": {"type": "integer", "minimum": 1},
            "col_span": {"type": "integer", "minimum": 1},
            "value": nullable_wrapper(json!({"type": "string"})),
            "bbox": bbox_schema()
        }
    })
}

// Hàm `row_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `row_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn row_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["row_index", "page_index", "bbox", "cells"],
        "properties": {
            "row_index": index_schema(),
            "page_index": index_schema(),
            "bbox": bbox_schema(),
            "cells": {"type": "array", "items": cell_schema()}
        }
    })
}

// Hàm `table_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `table_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn table_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["table_index", "page_index", "bbox", "columns", "row_count", "rows"],
        "properties": {
            "table_index": index_schema(),
            "page_index": index_schema(),
            "bbox": bbox_schema(),
            "columns": {"type": "array", "minItems": 1, "items": column_schema()},
            "row_count": {"type": "integer", "minimum": 1},
            "rows": {"type": "array", "items": row_schema()}
        }
    })
}

// Hàm `footer_key_value_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `footer_key_value_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn footer_key_value_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", "key", "value", "page_index", "bbox"],
        "properties": {
            "kind": {"const": "key_value"},
            "key": wrapper_schema(json!({"type": "string"})),
            "value": wrapper_schema(json!({"type": "string"})),
            "page_index": index_schema(),
            "bbox": bbox_schema()
        }
    })
}

// Hàm `footer_signature_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `footer_signature_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn footer_signature_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", "label", "text", "page_index", "bbox"],
        "properties": {
            "kind": {"const": "signature"},
            "label": nullable_wrapper(json!({"type": "string"})),
            "text": nullable_wrapper(json!({"type": "string"})),
            "page_index": index_schema(),
            "bbox": bbox_schema()
        }
    })
}

// Hàm `footer_text_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `footer_text_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn footer_text_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["kind", "text", "page_index", "bbox"],
        "properties": {
            "kind": {"const": "text"},
            "text": wrapper_schema(json!({"type": "string"})),
            "page_index": index_schema(),
            "bbox": bbox_schema()
        }
    })
}

// Hàm `footer_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `footer_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn footer_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["key_value_pairs", "signature_regions", "text_regions"],
        "properties": {
            "key_value_pairs": {"type": "array", "maxItems": 10, "items": footer_key_value_schema()},
            "signature_regions": {"type": "array", "maxItems": 20, "items": footer_signature_schema()},
            "text_regions": {"type": "array", "maxItems": 20, "items": footer_text_schema()}
        }
    })
}

/// Hàm `structured_output_schema` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `structured_output_schema` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn structured_output_schema() -> Value {
    json!({
        "type": "object",
        "additionalProperties": false,
        "required": ["document_metadata", "pages", "tables", "footer"],
        "properties": {
            "document_metadata": metadata_schema(),
            "pages": {"type": "array", "minItems": 1, "items": page_schema()},
            "tables": {"type": "array", "items": table_schema()},
            "footer": footer_schema()
        }
    })
}

// Hàm `validate_bbox` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_bbox` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_bbox(value: &Value, path: &str) -> Result<(), DeepInfraError> {
    let bbox = value
        .as_array()
        .ok_or_else(|| DeepInfraError::InvalidResponse(format!("{path} must be an array")))?;
    if bbox.len() != 4
        || bbox.iter().any(|coordinate| {
            coordinate
                .as_f64()
                .is_none_or(|number| !number.is_finite() || number < 0.0)
        })
    {
        return Err(DeepInfraError::InvalidResponse(format!(
            "{path} must contain four finite, non-negative numbers"
        )));
    }
    if bbox[0].as_f64() > bbox[2].as_f64() || bbox[1].as_f64() > bbox[3].as_f64() {
        return Err(DeepInfraError::InvalidResponse(format!(
            "{path} coordinates must satisfy x_min <= x_max and y_min <= y_max"
        )));
    }
    Ok(())
}

// Hàm `validate_wrapper` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_wrapper` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_wrapper(value: &Value, path: &str) -> Result<(), DeepInfraError> {
    if value.is_null() {
        return Ok(());
    }
    let object = value.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse(format!("{path} must be an object or null"))
    })?;
    let value = object
        .get("value")
        .ok_or_else(|| DeepInfraError::InvalidResponse(format!("{path}.value is required")))?;
    let confidence = object
        .get("confidence")
        .and_then(Value::as_f64)
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("{path}.confidence must be a number"))
        })?;
    if !(0.0..=1.0).contains(&confidence) {
        return Err(DeepInfraError::InvalidResponse(format!(
            "{path}.confidence must be between 0 and 1"
        )));
    }
    if value.is_null() {
        if confidence >= 0.5 {
            return Err(DeepInfraError::InvalidResponse(format!(
                "{path}.value null requires confidence below 0.5"
            )));
        }
    } else if value.as_str().is_none() {
        return Err(DeepInfraError::InvalidResponse(format!(
            "{path}.value must be a string or null"
        )));
    }
    validate_bbox(
        object
            .get("bbox")
            .ok_or_else(|| DeepInfraError::InvalidResponse(format!("{path}.bbox is required")))?,
        &format!("{path}.bbox"),
    )
}

// Hàm `validate_index` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_index` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_index(value: &Value, path: &str, expected: usize) -> Result<(), DeepInfraError> {
    let actual = value.as_u64().and_then(|value| usize::try_from(value).ok());
    if actual != Some(expected) {
        return Err(DeepInfraError::InvalidResponse(format!(
            "{path} must be {expected}"
        )));
    }
    Ok(())
}

// Hàm `validate_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_page(page: &Value, index: usize) -> Result<(), DeepInfraError> {
    let object = page.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse(format!("pages[{index}] must be an object"))
    })?;
    validate_index(
        object.get("page_index").unwrap_or(&Value::Null),
        "page_index",
        index,
    )?;
    for field in ["width", "height"] {
        let value = object.get(field).and_then(Value::as_f64).ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("pages[{index}].{field} must be a number"))
        })?;
        if value <= 0.0 {
            return Err(DeepInfraError::InvalidResponse(format!(
                "pages[{index}].{field} must be positive"
            )));
        }
    }
    Ok(())
}

// Hàm `validate_metadata` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_metadata` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_metadata(metadata: &Value) -> Result<(), DeepInfraError> {
    let object = metadata.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse("document_metadata must be an object".into())
    })?;
    for field in ["title", "issued_date", "issuer_name"] {
        let value = object.get(field).ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("document_metadata is missing `{field}`"))
        })?;
        validate_wrapper(value, &format!("document_metadata.{field}"))?;
    }
    for (flag_field, detail_field) in [
        ("has_national_header", "national_header"),
        ("has_national_motto", "national_motto"),
    ] {
        let present = object
            .get(flag_field)
            .and_then(Value::as_bool)
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!(
                    "document_metadata.{flag_field} must be boolean"
                ))
            })?;
        let detail = object.get(detail_field).ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!(
                "document_metadata is missing `{detail_field}`"
            ))
        })?;
        if present && detail.is_null() {
            return Err(DeepInfraError::InvalidResponse(format!(
                "document_metadata.{detail_field} is required when {flag_field} is true"
            )));
        }
        if !present && !detail.is_null() {
            return Err(DeepInfraError::InvalidResponse(format!(
                "document_metadata.{detail_field} must be null when {flag_field} is false"
            )));
        }
        validate_wrapper(detail, &format!("document_metadata.{detail_field}"))?;
        if present {
            let value = detail["value"].as_str().unwrap_or("");
            if value.trim().is_empty() {
                return Err(DeepInfraError::InvalidResponse(format!(
                    "document_metadata.{detail_field}.value must not be empty"
                )));
            }
        }
    }
    Ok(())
}

// Hàm `validate_column` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_column` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_column(column: &Value, index: usize) -> Result<(), DeepInfraError> {
    let object = column.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse(format!("columns[{index}] must be an object"))
    })?;
    validate_index(
        object.get("column_index").unwrap_or(&Value::Null),
        &format!("columns[{index}].column_index"),
        index,
    )?;
    validate_wrapper(
        object.get("name").ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("columns[{index}].name is required"))
        })?,
        &format!("columns[{index}].name"),
    )?;
    validate_bbox(
        object.get("bbox").unwrap_or(&Value::Null),
        &format!("columns[{index}].bbox"),
    )
}

// Hàm `validate_row` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_row` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_row(
    row: &Value,
    index: usize,
    column_count: usize,
    page_count: usize,
    row_count: usize,
    occupied_columns: &[usize],
    row_gap: usize,
) -> Result<(Vec<usize>, bool), DeepInfraError> {
    let object = row.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse(format!("rows[{index}] must be an object"))
    })?;
    let physical_row_index = object
        .get("row_index")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("rows[{index}].row_index is invalid"))
        })?;
    if physical_row_index >= row_count {
        return Err(DeepInfraError::InvalidResponse(format!(
            "rows[{index}].row_index is out of range"
        )));
    }
    let page_index = object
        .get("page_index")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("rows[{index}].page_index is invalid"))
        })?;
    if page_index >= page_count {
        return Err(DeepInfraError::InvalidResponse(format!(
            "rows[{index}].page_index is out of range"
        )));
    }
    validate_bbox(
        object.get("bbox").unwrap_or(&Value::Null),
        &format!("rows[{index}].bbox"),
    )?;
    let cells = object
        .get("cells")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("rows[{index}].cells must be an array"))
        })?;
    let mut next_occupied = occupied_columns.to_vec();
    for occupied in &mut next_occupied {
        *occupied = occupied.saturating_sub(row_gap);
    }
    let mut has_content = false;
    let mut next_column = 0;
    for (cell_index, cell) in cells.iter().enumerate() {
        while next_column < column_count && next_occupied[next_column] > 0 {
            next_column += 1;
        }
        let cell = cell.as_object().ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!(
                "rows[{index}].cells[{cell_index}] must be an object"
            ))
        })?;
        let column_index = cell
            .get("column_index")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!(
                    "rows[{index}].cells[{cell_index}].column_index is invalid"
                ))
            })?;
        let row_span = cell
            .get("row_span")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .filter(|value| *value > 0)
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!(
                    "rows[{index}].cells[{cell_index}].row_span must be positive"
                ))
            })?;
        let col_span = cell
            .get("col_span")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .filter(|value| *value > 0)
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!(
                    "rows[{index}].cells[{cell_index}].col_span must be positive"
                ))
            })?;
        if column_index != next_column
            || column_index >= column_count
            || col_span > column_count - column_index
        {
            return Err(DeepInfraError::InvalidResponse(format!(
                "rows[{index}].cells[{cell_index}] does not cover columns in order"
            )));
        }
        if row_span > row_count - physical_row_index {
            return Err(DeepInfraError::InvalidResponse(format!(
                "rows[{index}].cells[{cell_index}] row span exceeds table"
            )));
        }
        if (column_index..column_index + col_span).any(|column| next_occupied[column] > 0) {
            return Err(DeepInfraError::InvalidResponse(format!(
                "rows[{index}].cells[{cell_index}] overlaps a merged cell"
            )));
        }
        let cell_value = cell.get("value").ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!(
                "rows[{index}].cells[{cell_index}].value is required"
            ))
        })?;
        validate_wrapper(
            cell_value,
            &format!("rows[{index}].cells[{cell_index}].value"),
        )?;
        if !cell_value.is_null() {
            has_content = true;
        }
        validate_bbox(
            cell.get("bbox").unwrap_or(&Value::Null),
            &format!("rows[{index}].cells[{cell_index}].bbox"),
        )?;
        for occupied in &mut next_occupied[column_index..column_index + col_span] {
            *occupied = row_span;
        }
        next_column += col_span;
    }
    while next_column < column_count && next_occupied[next_column] > 0 {
        next_column += 1;
    }
    if next_column != column_count {
        return Err(DeepInfraError::InvalidResponse(format!(
            "rows[{index}] must cover all {column_count} columns"
        )));
    }
    if !has_content {
        return Err(DeepInfraError::InvalidResponse(format!(
            "rows[{index}] is empty and must be omitted"
        )));
    }
    Ok((next_occupied, has_content))
}

// Hàm `validate_table` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_table` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_table(table: &Value, index: usize, page_count: usize) -> Result<(), DeepInfraError> {
    let object = table.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse(format!("tables[{index}] must be an object"))
    })?;
    validate_index(
        object.get("table_index").unwrap_or(&Value::Null),
        &format!("tables[{index}].table_index"),
        index,
    )?;
    let page_index = object
        .get("page_index")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("tables[{index}].page_index is invalid"))
        })?;
    if page_index >= page_count {
        return Err(DeepInfraError::InvalidResponse(format!(
            "tables[{index}].page_index is out of range"
        )));
    }
    validate_bbox(
        object.get("bbox").unwrap_or(&Value::Null),
        &format!("tables[{index}].bbox"),
    )?;
    let columns = object
        .get("columns")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("tables[{index}].columns must be an array"))
        })?;
    if columns.is_empty() {
        return Err(DeepInfraError::InvalidResponse(format!(
            "tables[{index}].columns must not be empty"
        )));
    }
    for (column_index, column) in columns.iter().enumerate() {
        validate_column(column, column_index)?;
    }
    let row_count = object
        .get("row_count")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .filter(|value| *value > 0)
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("tables[{index}].row_count is invalid"))
        })?;
    let rows = object
        .get("rows")
        .and_then(Value::as_array)
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("tables[{index}].rows must be an array"))
        })?;
    let mut occupied_columns = vec![0; columns.len()];
    let mut previous_row_index = None;
    for (index, row) in rows.iter().enumerate() {
        let physical_row_index = row
            .get("row_index")
            .and_then(Value::as_u64)
            .and_then(|value| usize::try_from(value).ok())
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!("rows[{index}].row_index is invalid"))
            })?;
        if previous_row_index.is_some_and(|previous| physical_row_index <= previous) {
            return Err(DeepInfraError::InvalidResponse(format!(
                "tables[{index}].rows must have strictly increasing row_index"
            )));
        }
        let row_gap = previous_row_index.map_or(1, |previous| physical_row_index - previous);
        let (next_occupied, _) = validate_row(
            row,
            index,
            columns.len(),
            page_count,
            row_count,
            &occupied_columns,
            row_gap,
        )?;
        occupied_columns = next_occupied;
        previous_row_index = Some(physical_row_index);
    }
    if let Some(last_row_index) = previous_row_index {
        let remaining_physical_rows = row_count - last_row_index;
        if occupied_columns
            .iter()
            .any(|remaining| *remaining > remaining_physical_rows)
        {
            return Err(DeepInfraError::InvalidResponse(format!(
                "tables[{index}] contains a merged cell beyond its final row"
            )));
        }
    }
    Ok(())
}

// Hàm `bbox_coordinates` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bbox_coordinates` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bbox_coordinates(value: &Value) -> Option<[f64; 4]> {
    let values = value
        .as_array()?
        .iter()
        .map(Value::as_f64)
        .collect::<Option<Vec<_>>>()?;
    Some([values[0], values[1], values[2], values[3]])
}

// Hàm `bboxes_overlap` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bboxes_overlap` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bboxes_overlap(left: &Value, right: &Value) -> bool {
    let Some(left) = bbox_coordinates(left) else {
        return false;
    };
    let Some(right) = bbox_coordinates(right) else {
        return false;
    };
    left[0] < right[2] && right[0] < left[2] && left[1] < right[3] && right[1] < left[3]
}

// Hàm `bbox_inside_page` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `bbox_inside_page` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn bbox_inside_page(bbox: &Value, page: &Value) -> bool {
    let Some(bbox) = bbox_coordinates(bbox) else {
        return false;
    };
    let width = page.get("width").and_then(Value::as_f64).unwrap_or(0.0);
    let height = page.get("height").and_then(Value::as_f64).unwrap_or(0.0);
    bbox[2] <= width && bbox[3] <= height
}

// Hàm `validate_footer_region_bounds` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_footer_region_bounds` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_footer_region_bounds(
    object: &serde_json::Map<String, Value>,
    path: &str,
    pages: &[Value],
    tables: &[Value],
) -> Result<(), DeepInfraError> {
    let page_index = object
        .get("page_index")
        .and_then(Value::as_u64)
        .and_then(|value| usize::try_from(value).ok())
        .ok_or_else(|| DeepInfraError::InvalidResponse(format!("{path}.page_index is invalid")))?;
    let page = pages.get(page_index).ok_or_else(|| {
        DeepInfraError::InvalidResponse(format!("{path}.page_index is out of range"))
    })?;
    let bbox = object
        .get("bbox")
        .ok_or_else(|| DeepInfraError::InvalidResponse(format!("{path}.bbox is required")))?;
    validate_bbox(bbox, &format!("{path}.bbox"))?;
    if !bbox_inside_page(bbox, page) {
        return Err(DeepInfraError::InvalidResponse(format!(
            "{path}.bbox exceeds page bounds"
        )));
    }
    for (table_index, table) in tables.iter().enumerate() {
        if table.get("page_index") == Some(&Value::from(page_index))
            && table
                .get("bbox")
                .is_some_and(|table_bbox| bboxes_overlap(bbox, table_bbox))
        {
            return Err(DeepInfraError::InvalidResponse(format!(
                "{path}.bbox overlaps tables[{table_index}]"
            )));
        }
    }
    Ok(())
}

// Hàm `validate_footer_regions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_footer_regions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_footer_regions(
    footer: &Value,
    pages: &[Value],
    tables: &[Value],
) -> Result<(), DeepInfraError> {
    let object = footer
        .as_object()
        .ok_or_else(|| DeepInfraError::InvalidResponse("footer must be an object".into()))?;
    for field in ["key_value_pairs", "signature_regions", "text_regions"] {
        if !object.get(field).is_some_and(Value::is_array) {
            return Err(DeepInfraError::InvalidResponse(format!(
                "footer.{field} must be an array"
            )));
        }
    }
    let pairs = object["key_value_pairs"].as_array().unwrap();
    if pairs.len() > 10 {
        return Err(DeepInfraError::InvalidResponse(
            "footer.key_value_pairs must contain at most 10 entries".into(),
        ));
    }
    let mut regions = Vec::new();
    for (field, expected_kind) in [
        ("key_value_pairs", "key_value"),
        ("signature_regions", "signature"),
        ("text_regions", "text"),
    ] {
        for (index, entry) in object[field].as_array().unwrap().iter().enumerate() {
            let path = format!("footer.{field}[{index}]");
            let entry = entry.as_object().ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!("{path} must be an object"))
            })?;
            if entry.get("kind").and_then(Value::as_str) != Some(expected_kind) {
                return Err(DeepInfraError::InvalidResponse(format!(
                    "{path}.kind must be `{expected_kind}`"
                )));
            }
            match expected_kind {
                "key_value" => {
                    validate_wrapper(
                        entry.get("key").unwrap_or(&Value::Null),
                        &format!("{path}.key"),
                    )?;
                    validate_wrapper(
                        entry.get("value").unwrap_or(&Value::Null),
                        &format!("{path}.value"),
                    )?;
                }
                "signature" => {
                    let label = entry.get("label").ok_or_else(|| {
                        DeepInfraError::InvalidResponse(format!("{path}.label is required"))
                    })?;
                    let text = entry.get("text").ok_or_else(|| {
                        DeepInfraError::InvalidResponse(format!("{path}.text is required"))
                    })?;
                    validate_wrapper(label, &format!("{path}.label"))?;
                    validate_wrapper(text, &format!("{path}.text"))?;
                    if label.is_null() && text.is_null() {
                        return Err(DeepInfraError::InvalidResponse(format!(
                            "{path} must contain label or text"
                        )));
                    }
                }
                _ => validate_wrapper(
                    entry.get("text").unwrap_or(&Value::Null),
                    &format!("{path}.text"),
                )?,
            }
            validate_footer_region_bounds(entry, &path, pages, tables)?;
            let page_index = entry["page_index"].as_u64().unwrap() as usize;
            let bbox = &entry["bbox"];
            for (previous_page, previous_bbox) in &regions {
                if *previous_page == page_index && bboxes_overlap(previous_bbox, bbox) {
                    return Err(DeepInfraError::InvalidResponse(format!(
                        "{path}.bbox overlaps another footer region"
                    )));
                }
            }
            regions.push((page_index, bbox.clone()));
        }
    }
    for (index, pair) in pairs.iter().enumerate() {
        for other in pairs.iter().skip(index + 1) {
            if pair["page_index"] == other["page_index"]
                && pair["key"]["value"]
                    .as_str()
                    .map(str::trim)
                    .eq(&other["key"]["value"].as_str().map(str::trim))
                && pair["value"]["value"] == other["value"]["value"]
            {
                return Err(DeepInfraError::InvalidResponse(
                    "footer contains duplicate key/value pairs".into(),
                ));
            }
        }
    }
    Ok(())
}

// Hàm `validate_document_shape` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `validate_document_shape` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn validate_document_shape(document: &Value) -> Result<(), DeepInfraError> {
    let object = document.as_object().ok_or_else(|| {
        DeepInfraError::InvalidResponse("structured response root must be an object".into())
    })?;
    for field in ["document_metadata", "pages", "tables", "footer"] {
        if !object.contains_key(field) {
            return Err(DeepInfraError::InvalidResponse(format!(
                "structured response is missing `{field}`"
            )));
        }
    }
    validate_metadata(&object["document_metadata"])?;
    let pages = object["pages"]
        .as_array()
        .ok_or_else(|| DeepInfraError::InvalidResponse("pages must be an array".into()))?;
    if pages.is_empty() {
        return Err(DeepInfraError::InvalidResponse(
            "pages must not be empty".into(),
        ));
    }
    for (index, page) in pages.iter().enumerate() {
        validate_page(page, index)?;
    }
    let tables = object["tables"]
        .as_array()
        .ok_or_else(|| DeepInfraError::InvalidResponse("tables must be an array".into()))?;
    for (index, table) in tables.iter().enumerate() {
        validate_table(table, index, pages.len())?;
    }
    validate_footer_regions(&object["footer"], pages, tables)?;
    Ok(())
}

// Hàm `parse_vietnamese_vnd_integer` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `parse_vietnamese_vnd_integer` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn parse_vietnamese_vnd_integer(value: &str) -> Result<i64, DeepInfraError> {
    let normalized = value
        .trim()
        .replace([' ', '\u{00a0}'], "")
        .trim_end_matches(['đ', '₫'])
        .trim_end_matches("VND")
        .to_owned();
    if normalized.is_empty() || normalized.contains(',') || normalized.contains('-') {
        return Err(DeepInfraError::InvalidResponse(format!(
            "cannot parse VND integer `{value}`"
        )));
    }
    let digits = normalized.replace('.', "");
    if digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit()) {
        return Err(DeepInfraError::InvalidResponse(format!(
            "cannot parse VND integer `{value}`"
        )));
    }
    digits.parse::<i64>().map_err(|_| {
        DeepInfraError::InvalidResponse(format!("VND integer is out of range `{value}`"))
    })
}

/// Hàm `calculate_subtotal` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `calculate_subtotal` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn calculate_subtotal(
    document: &Value,
    source_item_indices: &[usize],
    source_field: &str,
) -> Result<i64, DeepInfraError> {
    if source_field != "amount" {
        return Err(DeepInfraError::InvalidResponse(format!(
            "unsupported subtotal source field `{source_field}`"
        )));
    }
    let items = document
        .get("items")
        .and_then(Value::as_array)
        .ok_or_else(|| DeepInfraError::InvalidResponse("items must be an array".into()))?;
    source_item_indices.iter().try_fold(0_i64, |sum, index| {
        let item = items.get(*index).ok_or_else(|| {
            DeepInfraError::InvalidResponse(format!("subtotal item index {index} is out of range"))
        })?;
        let amount = item
            .get(source_field)
            .and_then(|field| field.get("value"))
            .and_then(Value::as_str)
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!(
                    "items[{index}].{source_field}.value is required"
                ))
            })?;
        let amount = parse_vietnamese_vnd_integer(amount)?;
        sum.checked_add(amount)
            .ok_or_else(|| DeepInfraError::InvalidResponse("subtotal exceeds integer range".into()))
    })
}

/// Hàm `parse_and_finalize_document` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `parse_and_finalize_document` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn parse_and_finalize_document(document: Value) -> Result<Value, DeepInfraError> {
    validate_document_shape(&document)?;

    /* Temporarily disabled: subtotal computation is retained for later re-enabling.
    let total_count = document
        .get("totals")
        .and_then(Value::as_array)
        .ok_or_else(|| DeepInfraError::InvalidResponse("totals must be an array".into()))?
        .len();
    for index in 0..total_count {
        let (indices, source_field) = {
            let total = document
                .get("totals")
                .and_then(Value::as_array)
                .and_then(|totals| totals.get(index))
                .ok_or_else(|| {
                    DeepInfraError::InvalidResponse(format!("totals[{index}] is missing"))
                })?;
            let object = total.as_object().ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!("totals[{index}] must be an object"))
            })?;
            validate_wrapper(
                object.get("name").unwrap_or(&Value::Null),
                &format!("totals[{index}].name"),
            )?;
            let name = object["name"]
                .get("value")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    DeepInfraError::InvalidResponse(format!(
                        "totals[{index}].name.value is required"
                    ))
                })?;
            if name != "subtotal" {
                return Err(DeepInfraError::InvalidResponse(format!(
                    "totals[{index}].name.value must be `subtotal`"
                )));
            }
            let references = object
                .get("source_item_indices")
                .and_then(Value::as_array)
                .ok_or_else(|| {
                    DeepInfraError::InvalidResponse(format!(
                        "totals[{index}].source_item_indices must be an array"
                    ))
                })?;
            let indices = references
                .iter()
                .map(|value| {
                    value
                        .as_u64()
                        .and_then(|index| usize::try_from(index).ok())
                        .ok_or_else(|| {
                            DeepInfraError::InvalidResponse(format!(
                                "totals[{index}].source_item_indices must contain integers"
                            ))
                        })
                })
                .collect::<Result<Vec<_>, _>>()?;
            let source_field = object
                .get("source_field")
                .and_then(Value::as_str)
                .ok_or_else(|| {
                    DeepInfraError::InvalidResponse(format!(
                        "totals[{index}].source_field must be a string"
                    ))
                })?
                .to_owned();
            (indices, source_field)
        };
        let subtotal = calculate_subtotal(&document, &indices, &source_field)?;
        let total = document
            .get_mut("totals")
            .and_then(Value::as_array_mut)
            .and_then(|totals| totals.get_mut(index))
            .and_then(Value::as_object_mut)
            .ok_or_else(|| {
                DeepInfraError::InvalidResponse(format!("totals[{index}] is missing"))
            })?;
        total.insert(
            "value".into(),
            json!({
                "value": subtotal.to_string(),
                "confidence": 1.0,
                "source": {"text": "computed subtotal", "bbox": [0, 0, 0, 0]}
            }),
        );
    }
    */

    Ok(document)
}

/// Hàm `parse_document` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `parse_document` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn parse_document(text: &str) -> Result<OcrDocument, DeepInfraError> {
    let document: Value = serde_json::from_str(text).map_err(|error| {
        DeepInfraError::InvalidResponse(format!("model returned invalid JSON: {error}"))
    })?;
    let document = parse_and_finalize_document(document)?;
    serde_json::from_value(document).map_err(|error| {
        DeepInfraError::InvalidResponse(format!("invalid OCR document model: {error}"))
    })
}

// Hàm `build_request` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `build_request` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn build_request(
    config: &DeepInfraConfig,
    image_url: String,
) -> Result<async_openai::types::chat::CreateChatCompletionRequest, DeepInfraError> {
    CreateChatCompletionRequestArgs::default()
        .model(config.model())
        .temperature(config.temperature())
        .stream(config.streaming())
        .messages(vec![
            ChatCompletionRequestSystemMessage {
                content: ChatCompletionRequestSystemMessageContent::Text(
                    DEFAULT_DEEPINFRA_SYSTEM_PROMPT.into(),
                ),
                name: None,
            }
            .into(),
            ChatCompletionRequestUserMessage {
                content: ChatCompletionRequestUserMessageContent::Array(vec![
                    ChatCompletionRequestMessageContentPartText {
                        text: DEFAULT_DEEPINFRA_HUMAN_PROMPT.into(),
                        prompt_cache_breakpoint: None,
                    }
                    .into(),
                    ChatCompletionRequestMessageContentPartImage {
                        image_url: ImageUrl {
                            url: image_url,
                            detail: None,
                        },
                        prompt_cache_breakpoint: None,
                    }
                    .into(),
                ]),
                name: None,
            }
            .into(),
        ])
        .response_format(ResponseFormat::JsonSchema {
            json_schema: ResponseFormatJsonSchema {
                description: Some("Structured invoice and document OCR".into()),
                name: "invoice_document_ocr".into(),
                schema: structured_output_schema(),
                strict: Some(true),
            },
        })
        .build()
        .map_err(|error| DeepInfraError::Request(error.to_string()))
}

/// Hàm `join_stream_chunks` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `join_stream_chunks` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn join_stream_chunks<I>(chunks: I) -> String
where
    I: IntoIterator<Item = Option<&'static str>>,
{
    chunks.into_iter().flatten().collect()
}

// Hàm `extract_response_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `extract_response_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn extract_response_text(
    response: &async_openai::types::chat::CreateChatCompletionResponse,
) -> Result<String, DeepInfraError> {
    response
        .choices
        .first()
        .and_then(|choice| choice.message.content.as_deref())
        .map(str::to_owned)
        .ok_or_else(|| {
            DeepInfraError::InvalidResponse("response did not contain text content".into())
        })
}

// Hàm `request_text` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `request_text` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
async fn request_text(
    client: &Client<OpenAIConfig>,
    request: async_openai::types::chat::CreateChatCompletionRequest,
    streaming: bool,
) -> Result<String, DeepInfraError> {
    if !streaming {
        return extract_response_text(
            &client
                .chat()
                .create(request)
                .await
                .map_err(|error| DeepInfraError::Request(error.to_string()))?,
        );
    }

    let mut stream = client
        .chat()
        .create_stream(request)
        .await
        .map_err(|error| DeepInfraError::Request(error.to_string()))?;
    let mut text = String::new();
    while let Some(chunk) = stream.next().await {
        let chunk = chunk.map_err(|error| DeepInfraError::Request(error.to_string()))?;
        if let Some(content) = chunk
            .choices
            .first()
            .and_then(|choice| choice.delta.content.as_deref())
            .filter(|content| !content.is_empty())
        {
            text.push_str(content);
        }
    }
    Ok(text)
}

/// Hàm `run_deepinfra_document` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `run_deepinfra_document` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub async fn run_deepinfra_document(
    config: &DeepInfraConfig,
    image_path: &Path,
) -> Result<OcrDocument, DeepInfraError> {
    let report = run_deepinfra(config, image_path).await?;
    parse_document(&report.text)
}

/// Hàm `run_deepinfra_document_with_permit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `run_deepinfra_document_with_permit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub async fn run_deepinfra_document_with_permit(
    config: &DeepInfraConfig,
    image_path: &Path,
    permit: &RequestPermit,
) -> Result<OcrDocument, DeepInfraError> {
    let report = run_deepinfra_with_permit(config, image_path, Some(permit)).await?;
    parse_document(&report.text)
}

/// Hàm `run_deepinfra` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `run_deepinfra` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub async fn run_deepinfra(
    config: &DeepInfraConfig,
    image_path: &Path,
) -> Result<DeepInfraReport, DeepInfraError> {
    run_deepinfra_with_permit(config, image_path, None).await
}

// Hàm `run_deepinfra_with_permit` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `run_deepinfra_with_permit` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
async fn run_deepinfra_with_permit(
    config: &DeepInfraConfig,
    image_path: &Path,
    permit: Option<&RequestPermit>,
) -> Result<DeepInfraReport, DeepInfraError> {
    let total_started = Instant::now();
    let mime_type = image_mime_type(image_path).ok_or(DeepInfraError::UnsupportedImageType)?;
    let bytes = std::fs::read(image_path)?;
    let image_url = build_image_data_url(mime_type, &bytes);
    let client = Client::with_config(
        OpenAIConfig::new()
            .with_api_key(config.api_key.clone())
            .with_api_base(DEEPINFRA_BASE_URL),
    );
    let started = Instant::now();
    let mut last_error = None;
    let mut finalized = None;
    for attempt in 0..config.retries() {
        let result = async {
            if let Some(permit) = permit {
                permit.acquire().await.map_err(|error| match error {
                    crate::queue::OcrQueueError::Cancelled => DeepInfraError::Cancelled,
                    other => DeepInfraError::Request(other.to_string()),
                })?;
            }
            let request = build_request(config, image_url.clone())?;
            let text = request_text(&client, request, config.streaming()).await?;
            let document: Value = serde_json::from_str(&text).map_err(|error| {
                DeepInfraError::InvalidResponse(format!("model returned invalid JSON: {error}"))
            })?;
            parse_and_finalize_document(document)
        }
        .await;
        match result {
            Ok(document) => {
                finalized = Some(document);
                break;
            }
            Err(error) => {
                last_error = Some(error);
                if attempt + 1 < config.retries() {
                    eprintln!("DeepInfra attempt {} failed; retrying", attempt + 1);
                }
            }
        }
    }
    let finalized = finalized.ok_or_else(|| {
        last_error.expect("retry loop must record an error when no attempt succeeds")
    })?;
    let text = serde_json::to_string(&finalized)
        .map_err(|error| DeepInfraError::InvalidResponse(error.to_string()))?;
    Ok(DeepInfraReport {
        backend: "deepinfra".into(),
        model: config.model().into(),
        text,
        timings_ms: [
            ("request".into(), started.elapsed().as_secs_f64() * 1_000.0),
            (
                "total".into(),
                total_started.elapsed().as_secs_f64() * 1_000.0,
            ),
        ]
        .into_iter()
        .collect(),
    })
}

// Kiểu `_SchemaMarker` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `_SchemaMarker` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Deserialize)]
struct _SchemaMarker {
    #[allow(dead_code)]
    value: String,
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;

    // Hàm `vnd_integer_parser_accepts_dots_and_rejects_decimals` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `vnd_integer_parser_accepts_dots_and_rejects_decimals` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn vnd_integer_parser_accepts_dots_and_rejects_decimals() {
        assert_eq!(
            parse_vietnamese_vnd_integer("1.234.567 đ").unwrap(),
            1_234_567
        );
        assert!(parse_vietnamese_vnd_integer("1.234,50").is_err());
    }

    // Hàm `table_prompt_treats_each_cell_as_an_independent_evidence_region` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `table_prompt_treats_each_cell_as_an_independent_evidence_region` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn table_prompt_treats_each_cell_as_an_independent_evidence_region() {
        assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("Mỗi cell là một vùng độc lập"));
        assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("Không copy value"));
        assert!(
            DEFAULT_DEEPINFRA_SYSTEM_PROMPT
                .contains("không được lấy dữ liệu từ cell ở hàng/cột khác")
        );
    }

    // Hàm `table_prompt_has_partial_row_example_with_null_cells` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `table_prompt_has_partial_row_example_with_null_cells` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn table_prompt_has_partial_row_example_with_null_cells() {
        assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("row có dữ liệu nhưng cell 2 và 3 trống"));
        assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("value:null"));
        assert!(DEFAULT_DEEPINFRA_SYSTEM_PROMPT.contains("không được lấy dữ liệu từ dòng lân cận"));
    }

    // Hàm `prompts_require_compact_json_without_markdown_or_extra_whitespace` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `prompts_require_compact_json_without_markdown_or_extra_whitespace` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn prompts_require_compact_json_without_markdown_or_extra_whitespace() {
        for prompt in [
            DEFAULT_DEEPINFRA_SYSTEM_PROMPT,
            DEFAULT_DEEPINFRA_HUMAN_PROMPT,
        ] {
            assert!(prompt.contains("JSON compact"));
            assert!(prompt.contains("không xuống dòng"));
            assert!(prompt.contains("không trả về Markdown hoặc code fence"));
            assert!(prompt.contains("không thêm giải thích hoặc văn bản ngoài JSON"));
        }
    }

    // Hàm `prompts_define_confidence_as_character_accuracy_in_the_own_bbox` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `prompts_define_confidence_as_character_accuracy_in_the_own_bbox` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn prompts_define_confidence_as_character_accuracy_in_the_own_bbox() {
        for prompt in [
            DEFAULT_DEEPINFRA_SYSTEM_PROMPT,
            DEFAULT_DEEPINFRA_HUMAN_PROMPT,
        ] {
            assert!(prompt.contains("đọc đúng từng ký tự"));
            assert!(prompt.contains("chính vùng bbox của field hoặc cell đó"));
            assert!(prompt.contains("Không dùng confidence để biểu thị"));
            assert!(prompt.contains("không được trả confidence cao"));
            assert!(prompt.contains("value là null và confidence dưới 0.5"));
            assert!(prompt.contains(
                "Nếu value được suy ra từ cell khác hoặc từ quy luật bảng thì không được trả value"
            ));
            assert!(prompt.contains("0.95–1.00"));
            assert!(prompt.contains("0.80–0.94"));
            assert!(prompt.contains("0.50–0.79"));
            assert!(prompt.contains("0.00–0.49"));
        }
    }
}
