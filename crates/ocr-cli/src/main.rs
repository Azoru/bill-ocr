use std::{io::Write, path::PathBuf};

use clap::{Parser, ValueEnum};

use ocr_cli::deepinfra::{DeepInfraConfig, DeepInfraReport, run_deepinfra};
use ocr_cli::pipeline::{
    DEFAULT_DETECTION_THRESHOLD, DEFAULT_LAYOUT_CONFIDENCE_THRESHOLD, DEFAULT_MAX_DETECTION_SIDE,
    DEFAULT_RECOGNITION_THRESHOLD, OcrPipeline, resolve_dictionary_path,
};

#[derive(Clone, Debug, Default, ValueEnum)]
enum Backend {
    #[default]
    Paddleocr,
    Deepinfra,
}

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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();
    match args.backend {
        Backend::Paddleocr => run_paddleocr(args),
        Backend::Deepinfra => run_deepinfra_cli(args),
    }
}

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

fn required_path(
    path: Option<PathBuf>,
    message: &str,
) -> Result<PathBuf, Box<dyn std::error::Error>> {
    path.ok_or_else(|| message.to_owned().into())
}

#[cfg(test)]
mod tests {
    use clap::Parser;
    use ocr_cli::deepinfra::DeepInfraReport;

    #[test]
    fn deepinfra_cli_defaults_temperature_streaming_and_retries_to_safe_values() {
        let args = super::Args::try_parse_from(["ocr-cli", "--image", "receipt.png"])
            .expect("parse default CLI arguments");

        assert_eq!(args.temperature, 0.0);
        assert!(!args.stream);
        assert_eq!(args.retries, 3);
    }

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
