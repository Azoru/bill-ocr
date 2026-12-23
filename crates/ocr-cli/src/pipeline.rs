//! Pipeline OCR cục bộ điều phối detector, recognizer, layout và kết quả báo cáo. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::collections::BTreeMap;
use std::path::Path;
use std::time::Instant;

use image::{DynamicImage, GenericImageView, RgbImage, imageops::FilterType};
use ndarray::Array4;
use ort::{
    session::{Session, builder::AutoDevicePolicy},
    value::Tensor,
};
use serde::Serialize;

use crate::layout::{
    LayoutModelOutput, LayoutRegion, associate_ocr_regions, postprocess_layout, preprocess_layout,
};
use crate::postprocess::{
    component_to_box, components_from_probability_map, map_box_to_original, resize_for_detection,
};
use crate::recognition::{decode_ctc, preprocess_recognition, read_dictionary};

/// Hằng `DEFAULT_MAX_DETECTION_SIDE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_MAX_DETECTION_SIDE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_MAX_DETECTION_SIDE: u32 = 1_280;
/// Hằng `DEFAULT_DETECTION_THRESHOLD` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DETECTION_THRESHOLD` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DETECTION_THRESHOLD: f32 = 0.2;
/// Hằng `DEFAULT_DETECTION_BOX_THRESHOLD` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DETECTION_BOX_THRESHOLD` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DETECTION_BOX_THRESHOLD: f32 = 0.45;
/// Hằng `DEFAULT_RECOGNITION_THRESHOLD` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_RECOGNITION_THRESHOLD` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_RECOGNITION_THRESHOLD: f32 = 0.0;
/// Hằng `DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD: f32 = 0.5;
/// Hằng `DEFAULT_DICTIONARY_FILE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
/// Usage: đọc `DEFAULT_DICTIONARY_FILE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub const DEFAULT_DICTIONARY_FILE: &str = "ppocr_keys_v1.txt";

/// Hàm `resolve_dictionary_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `resolve_dictionary_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn resolve_dictionary_path(
    explicit: Option<&Path>,
    recognizer_path: &Path,
) -> std::path::PathBuf {
    explicit.map_or_else(
        || {
            recognizer_path
                .parent()
                .unwrap_or_else(|| Path::new("."))
                .join(DEFAULT_DICTIONARY_FILE)
        },
        Path::to_path_buf,
    )
}

/// Kiểu `DetectionOutput` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `DetectionOutput` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone)]
pub struct DetectionOutput {
    pub shape: Vec<usize>,
    pub values: Vec<f32>,
}

/// Hàm `validate_detection_output` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `validate_detection_output` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn validate_detection_output(output: &DetectionOutput) -> Result<(), PipelineError> {
    if output.shape.len() < 3 || output.values.is_empty() {
        return Err(PipelineError::ModelOutput(format!(
            "detector output must be a non-empty tensor with at least 3 dimensions, got {:?}",
            output.shape
        )));
    }
    let expected = output.shape.iter().product::<usize>();
    if expected != output.values.len() {
        return Err(PipelineError::ModelOutput(format!(
            "detector output shape {:?} contains {expected} elements but received {}",
            output.shape,
            output.values.len()
        )));
    }
    Ok(())
}

/// Kiểu `TextRegion` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `TextRegion` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone, Serialize)]
pub struct TextRegion {
    pub box_points: [[f32; 2]; 4],
    pub text: String,
    pub confidence: f32,
}

/// Kiểu `RecognitionOutput` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `RecognitionOutput` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone)]
pub struct RecognitionOutput {
    pub region: TextRegion,
    pub source_index: usize,
}

/// Kiểu `OcrReport` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrReport` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Clone, Serialize)]
pub struct OcrReport {
    pub image_width: u32,
    pub image_height: u32,
    pub text: String,
    pub regions: Vec<TextRegion>,
    pub timings_ms: BTreeMap<String, f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub layout: Option<Vec<LayoutRegion>>,
}

// Khối `impl` liên kết hành vi của `OcrReport` với các trait hoặc method được khai báo bên trong.
impl OcrReport {
    /// Hàm `with_layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `with_layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn with_layout(
        image_width: u32,
        image_height: u32,
        text: String,
        regions: Vec<TextRegion>,
        layout: Vec<LayoutRegion>,
    ) -> Self {
        Self {
            image_width,
            image_height,
            text,
            regions,
            timings_ms: BTreeMap::new(),
            layout: Some(layout),
        }
    }

    /// Hàm `to_json` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `to_json` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn to_json(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

/// Enum `PipelineError` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
/// Usage: tạo một variant của `PipelineError` rồi dùng `match`/helper method để xử lý từng trường hợp.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug)]
pub enum PipelineError {
    Image(image::ImageError),
    Io(std::io::Error),
    Model(ort::Error),
    ModelOutput(String),
    InvalidInput(String),
    Recognition(String),
}

// Khối `impl` liên kết hành vi của `std` với các trait hoặc method được khai báo bên trong.
impl std::fmt::Display for PipelineError {
    // Hàm `fmt` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `fmt` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Image(error) => write!(formatter, "image error: {error}"),
            Self::Io(error) => write!(formatter, "I/O error: {error}"),
            Self::Model(error) => write!(formatter, "ONNX Runtime error: {error}"),
            Self::ModelOutput(error) => write!(formatter, "model output error: {error}"),
            Self::InvalidInput(error) => write!(formatter, "invalid input: {error}"),
            Self::Recognition(error) => write!(formatter, "recognition error: {error}"),
        }
    }
}

// Khối `impl` liên kết hành vi của `std` với các trait hoặc method được khai báo bên trong.
impl std::error::Error for PipelineError {}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<image::ImageError> for PipelineError {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(error: image::ImageError) -> Self {
        Self::Image(error)
    }
}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<std::io::Error> for PipelineError {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(error: std::io::Error) -> Self {
        Self::Io(error)
    }
}

// Khối `impl` liên kết hành vi của `From` với các trait hoặc method được khai báo bên trong.
impl From<ort::Error> for PipelineError {
    // Hàm `from` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from(error: ort::Error) -> Self {
        Self::Model(error)
    }
}

/// Kiểu `OcrPipeline` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
/// Usage: khởi tạo `OcrPipeline` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub struct OcrPipeline {
    detector: Session,
    recognizer: Session,
    layout: Option<Session>,
    dictionary: Vec<String>,
    max_detection_side: u32,
    detection_threshold: f32,
    detection_box_threshold: f32,
    recognition_threshold: f32,
    layout_threshold: f32,
}

// Khối `impl` liên kết hành vi của `OcrPipeline` với các trait hoặc method được khai báo bên trong.
impl OcrPipeline {
    /// Hàm `load` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `load` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn load(
        detector_path: &Path,
        recognizer_path: &Path,
        dictionary_path: &Path,
    ) -> Result<Self, PipelineError> {
        let environment = ort::init().with_name("ocr-cli").build()?;
        let detector = Session::builder(&environment)?
            .with_auto_device(AutoDevicePolicy::PreferCPU)
            .map_err(|error| PipelineError::ModelOutput(error.to_string()))?
            .commit_from_file(detector_path)?;
        let recognizer = Session::builder(&environment)?
            .with_auto_device(AutoDevicePolicy::PreferCPU)
            .map_err(|error| PipelineError::ModelOutput(error.to_string()))?
            .commit_from_file(recognizer_path)?;
        let mut dictionary = read_dictionary(dictionary_path)?;
        if dictionary.is_empty() {
            return Err(PipelineError::InvalidInput("dictionary is empty".into()));
        }
        // CTCLabelDecode reserves index 0 for blank, then uses the dictionary
        // entries and the optional space class enabled by PP-OCRv6.
        dictionary.insert(0, String::new());
        dictionary.push(" ".into());
        Ok(Self {
            detector,
            recognizer,
            dictionary,
            max_detection_side: DEFAULT_MAX_DETECTION_SIDE,
            detection_threshold: DEFAULT_DETECTION_THRESHOLD,
            detection_box_threshold: DEFAULT_DETECTION_BOX_THRESHOLD,
            recognition_threshold: DEFAULT_RECOGNITION_THRESHOLD,
            layout: None,
            layout_threshold: DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD,
        })
    }

    /// Hàm `with_options` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `with_options` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn with_options(
        mut self,
        max_detection_side: u32,
        detection_threshold: f32,
        recognition_threshold: f32,
    ) -> Self {
        self.max_detection_side = max_detection_side.max(1);
        self.detection_threshold = detection_threshold.clamp(0.0, 1.0);
        self.recognition_threshold = recognition_threshold.clamp(0.0, 1.0);
        self
    }

    /// Hàm `with_layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `with_layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn with_layout(
        mut self,
        layout_path: &Path,
        confidence_threshold: f32,
    ) -> Result<Self, PipelineError> {
        let environment = ort::init().with_name("ocr-cli-layout").build()?;
        let layout = Session::builder(&environment)?
            .with_auto_device(AutoDevicePolicy::PreferCPU)
            .map_err(|error| PipelineError::ModelOutput(error.to_string()))?
            .commit_from_file(layout_path)?;
        self.layout = Some(layout);
        self.layout_threshold = confidence_threshold.clamp(0.0, 1.0);
        Ok(self)
    }

    /// Hàm `run` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    /// Usage: gọi `run` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    /// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    pub fn run(&mut self, image_path: &Path) -> Result<OcrReport, PipelineError> {
        let image = image::open(image_path)?;
        let (original_width, original_height) = image.dimensions();
        let mut timings_ms = BTreeMap::new();

        let started = Instant::now();
        let (detector_input, padded_width, padded_height, resized_width, resized_height) =
            preprocess_detection(&image, self.max_detection_side);
        let detector_value = Tensor::from_array(detector_input)?;
        let detector_outputs = self.detector.run(ort::inputs![detector_value])?;
        let detector_output = extract_probability_map(&detector_outputs)?;
        timings_ms.insert(
            "detection".into(),
            started.elapsed().as_secs_f64() * 1_000.0,
        );

        let started = Instant::now();
        let components = components_from_probability_map(
            &detector_output.values,
            detector_output.width,
            detector_output.height,
            self.detection_threshold,
        );
        let regions = components
            .into_iter()
            .filter(|component| {
                let component_width = component.x1.saturating_sub(component.x0).saturating_add(1);
                let component_height = component.y1.saturating_sub(component.y0).saturating_add(1);
                component_width >= 3
                    && component_height >= 3
                    && component.score >= self.detection_box_threshold
                    && (component.x0 as f32 * padded_width as f32 / detector_output.width as f32)
                        < resized_width as f32
                    && (component.y0 as f32 * padded_height as f32 / detector_output.height as f32)
                        < resized_height as f32
            })
            .map(|component| {
                let points = component_to_box(component);
                let scale_x = detector_output.width as f32 * resized_width as f32
                    / (padded_width as f32 * original_width as f32);
                let scale_y = detector_output.height as f32 * resized_height as f32
                    / (padded_height as f32 * original_height as f32);
                map_box_to_original(points, scale_x, scale_y, original_width, original_height)
            })
            .collect::<Vec<_>>();

        let mut recognized = Vec::with_capacity(regions.len());
        for (source_index, points) in regions.into_iter().enumerate() {
            let crop = crop_box(&image, points);
            let input = preprocess_recognition(&crop).map_err(PipelineError::Recognition)?;
            let value = Tensor::from_array(input)?;
            let outputs = self.recognizer.run(ort::inputs![value])?;
            let logits = extract_recognition_logits(&outputs)?;
            let dictionary = self
                .dictionary
                .iter()
                .map(String::as_str)
                .collect::<Vec<_>>();
            let decoded = decode_ctc(&logits, &dictionary).map_err(PipelineError::Recognition)?;
            if decoded.confidence >= self.recognition_threshold && !decoded.text.is_empty() {
                recognized.push(RecognitionOutput {
                    region: TextRegion {
                        box_points: points,
                        text: decoded.text,
                        confidence: decoded.confidence,
                    },
                    source_index,
                });
            }
        }
        timings_ms.insert(
            "recognition".into(),
            started.elapsed().as_secs_f64() * 1_000.0,
        );
        let recognized = order_recognition_results(recognized);
        let text = recognized
            .iter()
            .map(|result| result.region.text.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        let ocr_regions = recognized
            .into_iter()
            .map(|result| result.region)
            .collect::<Vec<_>>();
        let layout = if let Some(layout_session) = self.layout.as_mut() {
            let started = Instant::now();
            let input = preprocess_layout(&image);
            let value = Tensor::from_array(input)?;
            let outputs = layout_session.run(ort::inputs!["pixel_values" => value])?;
            let layout_output = extract_layout_output(&outputs)?;
            let mut layout = postprocess_layout(
                &layout_output,
                original_width,
                original_height,
                self.layout_threshold,
            )
            .map_err(PipelineError::ModelOutput)?;
            associate_ocr_regions(&mut layout, &ocr_regions);
            timings_ms.insert("layout".into(), started.elapsed().as_secs_f64() * 1_000.0);
            Some(layout)
        } else {
            None
        };
        Ok(OcrReport {
            image_width: original_width,
            image_height: original_height,
            text,
            regions: ocr_regions,
            timings_ms,
            layout,
        })
    }
}

/// Hàm `order_recognition_results` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `order_recognition_results` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn order_recognition_results(mut results: Vec<RecognitionOutput>) -> Vec<RecognitionOutput> {
    results.sort_by(|left, right| {
        let left_y = left
            .region
            .box_points
            .iter()
            .map(|point| point[1])
            .sum::<f32>()
            / 4.0;
        let right_y = right
            .region
            .box_points
            .iter()
            .map(|point| point[1])
            .sum::<f32>()
            / 4.0;
        let left_x = left
            .region
            .box_points
            .iter()
            .map(|point| point[0])
            .sum::<f32>()
            / 4.0;
        let right_x = right
            .region
            .box_points
            .iter()
            .map(|point| point[0])
            .sum::<f32>()
            / 4.0;
        left_y
            .total_cmp(&right_y)
            .then(left_x.total_cmp(&right_x))
            .then(left.source_index.cmp(&right.source_index))
    });
    results
}

// Hàm `preprocess_detection` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `preprocess_detection` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn preprocess_detection(image: &DynamicImage, max_side: u32) -> (Array4<f32>, u32, u32, u32, u32) {
    let (resized_width, resized_height) =
        resize_for_detection(image.width(), image.height(), max_side);
    let width = resized_width.div_ceil(32) * 32;
    let height = resized_height.div_ceil(32) * 32;
    let resized = image
        .resize_exact(resized_width, resized_height, FilterType::Lanczos3)
        .to_rgb8();
    let mut padded = image::RgbImage::from_pixel(width, height, image::Rgb([255, 255, 255]));
    image::imageops::replace(&mut padded, &resized, 0, 0);
    let mut tensor = Array4::zeros((1, 3, height as usize, width as usize));
    for y in 0..height {
        for x in 0..width {
            let pixel = padded.get_pixel(x, y).0;
            let mean = [0.485_f32, 0.456, 0.406];
            let std = [0.229_f32, 0.224, 0.225];
            for channel in 0..3 {
                tensor[[0, channel, y as usize, x as usize]] =
                    (f32::from(pixel[channel]) / 255.0 - mean[channel]) / std[channel];
            }
        }
    }
    (tensor, width, height, resized_width, resized_height)
}

// Kiểu `ProbabilityMap` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `ProbabilityMap` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct ProbabilityMap {
    width: usize,
    height: usize,
    values: Vec<f32>,
}

// Hàm `extract_probability_map` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `extract_probability_map` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn extract_probability_map(
    outputs: &ort::session::SessionOutputs<'_>,
) -> Result<ProbabilityMap, PipelineError> {
    if outputs.len() == 0 {
        return Err(PipelineError::ModelOutput(
            "detector returned no outputs".into(),
        ));
    }
    let (shape, values) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(PipelineError::Model)?;
    let shape = shape
        .iter()
        .map(|dimension| usize::try_from(*dimension).unwrap_or(0))
        .collect::<Vec<_>>();
    let raw = values.to_vec();
    validate_detection_output(&DetectionOutput {
        shape: shape.clone(),
        values: raw.clone(),
    })?;
    let height = *shape.last().unwrap_or(&0);
    let width = shape
        .get(shape.len().saturating_sub(2))
        .copied()
        .unwrap_or(0);
    if width == 0 || height == 0 || width * height > raw.len() {
        return Err(PipelineError::ModelOutput(format!(
            "detector output shape is not a probability map: {shape:?}"
        )));
    }
    Ok(ProbabilityMap {
        width,
        height,
        values: raw[raw.len() - width * height..].to_vec(),
    })
}

// Hàm `extract_layout_output` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `extract_layout_output` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn extract_layout_output(
    outputs: &ort::session::SessionOutputs<'_>,
) -> Result<LayoutModelOutput, PipelineError> {
    let extract = |name: &str| {
        let value = outputs.get(name).ok_or_else(|| {
            PipelineError::ModelOutput(format!("layout model did not return `{name}`"))
        })?;
        let (shape, values) = value
            .try_extract_tensor::<f32>()
            .map_err(PipelineError::Model)?;
        Ok::<_, PipelineError>((
            shape
                .iter()
                .map(|dimension| usize::try_from(*dimension).unwrap_or(0))
                .collect::<Vec<_>>(),
            values.to_vec(),
        ))
    };
    let (logits_shape, logits) = extract("logits")?;
    let (boxes_shape, boxes) = extract("pred_boxes")?;
    let (order_shape, order_logits) = extract("order_logits")?;
    Ok(LayoutModelOutput {
        logits_shape,
        logits,
        boxes_shape,
        boxes,
        order_shape,
        order_logits,
    })
}

// Hàm `extract_recognition_logits` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `extract_recognition_logits` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn extract_recognition_logits(
    outputs: &ort::session::SessionOutputs<'_>,
) -> Result<Vec<Vec<f32>>, PipelineError> {
    if outputs.len() == 0 {
        return Err(PipelineError::ModelOutput(
            "recognizer returned no outputs".into(),
        ));
    }
    let (shape, values) = outputs[0]
        .try_extract_tensor::<f32>()
        .map_err(PipelineError::Model)?;
    if shape.len() < 2 {
        return Err(PipelineError::ModelOutput(format!(
            "recognizer output shape is invalid: {shape:?}"
        )));
    }
    let classes = usize::try_from(*shape.last().unwrap_or(&0)).unwrap_or(0);
    if classes == 0 || values.len() % classes != 0 {
        return Err(PipelineError::ModelOutput(format!(
            "recognizer output shape is invalid: {shape:?}"
        )));
    }
    Ok(values.chunks(classes).map(<[f32]>::to_vec).collect())
}

// Hàm `crop_box` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `crop_box` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn crop_box(image: &DynamicImage, points: [[f32; 2]; 4]) -> RgbImage {
    let min_x = points
        .iter()
        .map(|point| point[0])
        .fold(f32::INFINITY, f32::min)
        .max(0.0) as u32;
    let min_y = points
        .iter()
        .map(|point| point[1])
        .fold(f32::INFINITY, f32::min)
        .max(0.0) as u32;
    let max_x = points
        .iter()
        .map(|point| point[0])
        .fold(0.0, f32::max)
        .min(image.width() as f32) as u32;
    let max_y = points
        .iter()
        .map(|point| point[1])
        .fold(0.0, f32::max)
        .min(image.height() as f32) as u32;
    let width = max_x.saturating_sub(min_x).max(1);
    let height = max_y.saturating_sub(min_y).max(1);
    image.crop_imm(min_x, min_y, width, height).to_rgb8()
}

/// Hàm `load_image_dimensions` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `load_image_dimensions` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[allow(dead_code)]
pub fn load_image_dimensions(path: &Path) -> Result<(u32, u32), PipelineError> {
    Ok(image::image_dimensions(path)?)
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;
    use crate::postprocess::BinaryComponent;

    // Hàm `preprocess_detection_uses_nchw` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `preprocess_detection_uses_nchw` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn preprocess_detection_uses_nchw() {
        let image = DynamicImage::ImageRgb8(RgbImage::from_pixel(8, 4, image::Rgb([255, 0, 0])));
        let (tensor, width, height, resized_width, resized_height) =
            preprocess_detection(&image, 8);
        assert_eq!((resized_width, resized_height), (8, 4));
        assert_eq!((width, height), (32, 32));
        assert_eq!(tensor.shape(), &[1, 3, 32, 32]);
        assert!((tensor[[0, 0, 0, 0]] - ((1.0 - 0.485) / 0.229)).abs() < 0.01);
    }

    // Hàm `detector_output_accepts_batch_height_width_layout` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `detector_output_accepts_batch_height_width_layout` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn detector_output_accepts_batch_height_width_layout() {
        let output = DetectionOutput {
            shape: vec![1, 2, 2],
            values: vec![0.0; 4],
        };

        validate_detection_output(&output).expect("three-dimensional probability maps are valid");
    }

    // Hàm `detector_component_with_three_pixels_on_each_axis_meets_minimum_size` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `detector_component_with_three_pixels_on_each_axis_meets_minimum_size` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn detector_component_with_three_pixels_on_each_axis_meets_minimum_size() {
        let component = BinaryComponent {
            x0: 4,
            y0: 8,
            x1: 6,
            y1: 10,
            score: 0.9,
        };

        let width = component.x1.saturating_sub(component.x0).saturating_add(1);
        let height = component.y1.saturating_sub(component.y0).saturating_add(1);

        assert_eq!((width, height), (3, 3));
    }
}
