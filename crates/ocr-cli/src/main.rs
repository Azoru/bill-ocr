//! Điểm vào của binary ứng dụng; khởi tạo logging rồi chuyển quyền cho app shell. Crate liên quan: `ocr-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{io::Write, path::PathBuf};

use clap::{Parser, ValueEnum};

use ocr_cli::deepinfra::{DeepInfraConfig, DeepInfraReport, run_deepinfra};
use ocr_cli::pipeline::{
    DEFAULT_DETECTION_THRESHOLD, DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD, DEFAULT_MAX_DETECTION_SIDE,
    DEFAULT_RECOGNITION_THRESHOLD, OcrPipeline, resolve_dictionary_path,
};

// Enum `Backend` biểu diễn các trạng thái hoặc lựa chọn hợp lệ của capability này.
// Usage: tạo một variant của `Backend` rồi dùng `match`/helper method để xử lý từng trường hợp.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Clone, Debug, Default, ValueEnum)]
enum Backend {
    #[default]
    Paddleocr,
    Deepinfra,
}

// Kiểu `Args` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Args` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Debug, Parser)]
#[command(name = "ocr-cli", about = "Run local PaddleOCR or DeepInfra OCR")]
struct Args {
    #[arg(long, value_enum, default_value_t = Backend::Paddleocr)]
    backend: Backend,
    #[arg(long, value_name = "PATH", required_if_eq("backend", "paddleocr"))]
    det_model: Option<PathBuf>,
    #[arg(long, value_name = "PATH", required_if_eq("backend", "paddleocr"))]
    rec_model: Option<PathBuf>,
    #[arg(
        long,
        value_name = "PATH",
        help = "Character dictionary; defaults to ppocr_keys_v1.txt beside the recognizer"
    )]
    dictionary: Option<PathBuf>,
    #[arg(long, value_name = "PATH")]
    image: PathBuf,
    #[arg(long, value_name = "PATH", help = "Optional PP-DocLayoutV3 ONNX model")]
    layout_model: Option<PathBuf>,
    #[arg(
        long,
        default_value_t = DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD,
        help = "Minimum PP-DocLayoutV3 class confidence"
    )]
    layout_confidence_threshold: f32,
    #[arg(long, default_value_t = DEFAULT_MAX_DETECTION_SIDE)]
    max_detection_side: u32,
    #[arg(long, default_value_t = DEFAULT_DETECTION_THRESHOLD)]
    detection_threshold: f32,
    #[arg(long, default_value_t = DEFAULT_RECOGNITION_THRESHOLD)]
    recognition_threshold: f32,
    #[arg(long, value_name = "MODEL", default_value = ocr_cli::deepinfra::DEFAULT_DEEPINFRA_MODEL)]
    deepinfra_model: String,
    #[arg(long, default_value_t = ocr_cli::deepinfra::DEFAULT_DEEPINFRA_TEMPERATURE, value_parser = parse_temperature)]
    temperature: f32,
    #[arg(long, default_value_t = 3, value_parser = parse_attempts)]
    retries: usize,
    #[arg(long, default_value_t = false)]
    stream: bool,
}

// Hàm `main` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `main` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    match args.backend {
        Backend::Paddleocr => run_paddleocr(args),
        Backend::Deepinfra => run_deepinfra_cli(args),
    }
}

// Hàm `run_paddleocr` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `run_paddleocr` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn run_paddleocr(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let det_model = required_path(args.det_model, "--det-model is required for paddleocr")?;
    let rec_model = required_path(args.rec_model, "--rec-model is required for paddleocr")?;
    let dictionary = resolve_dictionary_path(args.dictionary.as_deref(), &rec_model);
    let mut pipeline = OcrPipeline::load(&det_model, &rec_model, &dictionary)?.with_options(
        args.max_detection_side,
        args.detection_threshold,
        args.recognition_threshold,
    );
    if let Some(layout_model) = args.layout_model.as_deref() {
        pipeline = pipeline.with_layout(layout_model, args.layout_confidence_threshold)?;
    }
    let report = pipeline.run(&args.image)?;
    println!("{}", report.text);
    println!("\n--- JSON ---");
    println!("{}", report.to_json()?);
    Ok(())
}

// Hàm `run_deepinfra_cli` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `run_deepinfra_cli` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn run_deepinfra_cli(args: Args) -> Result<(), Box<dyn std::error::Error>> {
    let api_key = std::env::var("DEEPINFRA_API_KEY")?;
    let config = DeepInfraConfig::new_with_options(
        api_key,
        args.deepinfra_model,
        args.temperature,
        args.stream,
        args.retries,
    )?;
    let runtime = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()?;
    let report = runtime.block_on(run_deepinfra(&config, &args.image))?;
    write_deepinfra_report(&report, &mut std::io::stdout().lock())
}

// Hàm `write_deepinfra_report` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `write_deepinfra_report` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn write_deepinfra_report(
    report: &DeepInfraReport,
    output: &mut impl Write,
) -> Result<(), Box<dyn std::error::Error>> {
    let total_ms = report
        .timings_ms
        .get("total")
        .ok_or("DeepInfra report is missing total timing")?;
    writeln!(output, "{}", report.text)?;
    writeln!(output, "Tổng thời gian: {total_ms:.2} ms")?;
    writeln!(output, "\n--- JSON ---")?;
    writeln!(output, "{}", serde_json::to_string(report)?)?;
    Ok(())
}

// Hàm `parse_temperature` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `parse_temperature` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn parse_temperature(value: &str) -> Result<f32, String> {
    let temperature = value
        .parse::<f32>()
        .map_err(|_| "temperature must be a number between 0 and 2".to_owned())?;
    if (0.0..=2.0).contains(&temperature) {
        Ok(temperature)
    } else {
        Err("temperature must be between 0 and 2".to_owned())
    }
}

// Hàm `parse_attempts` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `parse_attempts` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn parse_attempts(value: &str) -> Result<usize, String> {
    let attempts = value
        .parse::<usize>()
        .map_err(|_| "retries must be an integer of at least 1".to_owned())?;
    if attempts >= 1 {
        Ok(attempts)
    } else {
        Err("retries must be at least 1".to_owned())
    }
}

// Hàm `required_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `required_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn required_path(
    path: Option<PathBuf>,
    message: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    path.ok_or_else(|| message.to_owned().into())
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use clap::Parser;
    use ocr_cli::deepinfra::DeepInfraReport;

    // Hàm `deepinfra_cli_defaults_temperature_streaming_and_retries_to_safe_values` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `deepinfra_cli_defaults_temperature_streaming_and_retries_to_safe_values` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn deepinfra_cli_defaults_temperature_streaming_and_retries_to_safe_values() {
        let args = super::Args::try_parse_from(["ocr-cli", "--image", "receipt.png"])
            .expect("parse default CLI arguments");

        assert_eq!(args.temperature, 0.0);
        assert!(!args.stream);
        assert_eq!(args.retries, 3);
    }

    // Hàm `deepinfra_cli_accepts_temperature_and_stream_flag` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `deepinfra_cli_accepts_temperature_and_stream_flag` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn deepinfra_cli_accepts_temperature_and_stream_flag() {
        let args = super::Args::try_parse_from([
            "ocr-cli",
            "--backend",
            "deepinfra",
            "--image",
            "receipt.png",
            "--temperature",
            "1.25",
            "--stream",
        ])
        .expect("parse DeepInfra CLI arguments");

        assert_eq!(args.temperature, 1.25);
        assert!(args.stream);
    }

    // Hàm `deepinfra_cli_accepts_retry_count_and_requires_at_least_one_attempt` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `deepinfra_cli_accepts_retry_count_and_requires_at_least_one_attempt` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn deepinfra_cli_accepts_retry_count_and_requires_at_least_one_attempt() {
        let args = super::Args::try_parse_from([
            "ocr-cli",
            "--backend",
            "deepinfra",
            "--image",
            "receipt.png",
            "--retries",
            "1",
        ])
        .expect("parse retry count");

        assert_eq!(args.retries, 1);
        assert!(
            super::Args::try_parse_from(["ocr-cli", "--image", "receipt.png", "--retries", "0",])
                .is_err()
        );
    }

    // Hàm `deepinfra_output_includes_total_time_in_terminal_and_json` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `deepinfra_output_includes_total_time_in_terminal_and_json` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn deepinfra_output_includes_total_time_in_terminal_and_json() {
        let report = DeepInfraReport {
            backend: "deepinfra".into(),
            model: "test-model".into(),
            text: "Hóa đơn ễ".into(),
            timings_ms: [("request".into(), 1_200.0), ("total".into(), 1_500.25)]
                .into_iter()
                .collect(),
        };
        let mut output = Vec::new();

        super::write_deepinfra_report(&report, &mut output).expect("write CLI report");

        let output = String::from_utf8(output).expect("UTF-8 CLI output");
        let (summary, json) = output
            .split_once("\n--- JSON ---\n")
            .expect("JSON separator");
        assert_eq!(summary, "Hóa đơn ễ\nTổng thời gian: 1500.25 ms\n");
        let json: serde_json::Value = serde_json::from_str(json).expect("JSON report");
        assert_eq!(json["text"], report.text);
        assert_eq!(json["timings_ms"]["total"], 1_500.25);
        assert_eq!(json["timings_ms"]["request"], 1_200.0);
    }
}
