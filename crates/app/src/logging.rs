//! Thiết lập logging và các formatter/redactor để tránh ghi dữ liệu nhạy cảm vào log. Crate liên quan: `app`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{
    fmt::{self, Write as _},
    fs::{self, File, OpenOptions},
    io::{self, IsTerminal, Write},
    path::{Path, PathBuf},
    sync::Mutex,
};

use chrono::Local;
use regex::{Captures, Regex};
use std::sync::OnceLock;
use tracing::span::{Attributes, Id, Record};
use tracing::{
    Event, Subscriber,
    field::{Field, Visit},
};
use tracing_log::NormalizeEvent as _;
use tracing_subscriber::{EnvFilter, Layer, layer::Context, prelude::*, registry::LookupSpan};

// Hằng `MAX_BYTES` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `MAX_BYTES` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const MAX_BYTES: u64 = 5_000_000;
// Hằng `RAW_FILES` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `RAW_FILES` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const RAW_FILES: usize = 5;

// Hàm `log_dir` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `log_dir` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn log_dir(debug: bool, workspace: &Path, executable: &Path) -> io::Result<PathBuf> {
    if debug {
        Ok(workspace.join("logs"))
    } else {
        Ok(executable
            .parent()
            .ok_or_else(|| io::Error::other("executable has no parent directory"))?
            .join("logs"))
    }
}

/// Hàm `init` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
/// Usage: gọi `init` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
/// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
pub fn init() -> Result<(), Box<dyn std::error::Error>> {
    let file = (|| -> io::Result<RollingFile> {
        let executable = std::env::current_exe()?;
        let workspace = Path::new(env!("CARGO_MANIFEST_DIR"))
            .parent()
            .and_then(Path::parent)
            .ok_or_else(|| io::Error::other("workspace directory is unavailable"))?;
        let dir = log_dir(cfg!(debug_assertions), workspace, &executable)?;
        RollingFile::open(dir, MAX_BYTES, &executable)
    })();
    let (layer, failure) = LogLayer::from_file_result(file);
    let filter = EnvFilter::try_from_default_env().unwrap_or_else(|_| EnvFilter::new("info"));
    tracing_subscriber::registry()
        .with(filter)
        .with(layer)
        .try_init()?;
    if let Some(error) = failure {
        return Err(error.into());
    }
    Ok(())
}

// Hàm `api_key_mask` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `api_key_mask` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn api_key_mask(value: &str) -> String {
    match value.find('-') {
        Some(i) if (1..=8).contains(&i) && value[..i].bytes().all(|c| c.is_ascii_alphabetic()) => {
            format!("{}***", &value[..=i])
        }
        _ => "***".to_owned(),
    }
}

// Best-effort detection, not a guarantee for arbitrary secrets: callers must not log
// sensitive data. Recognition relies on conventional labels and recognizable formats.
fn mask(text: &str) -> String {
    // Hằng `ANSI` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `ANSI` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static ANSI: OnceLock<Regex> = OnceLock::new();
    // Hằng `LABELED` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `LABELED` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static LABELED: OnceLock<Regex> = OnceLock::new();
    // Hằng `EMAIL` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `EMAIL` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static EMAIL: OnceLock<Regex> = OnceLock::new();
    // Hằng `PATH` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `PATH` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static PATH: OnceLock<Regex> = OnceLock::new();
    // Hằng `PHONE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `PHONE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static PHONE: OnceLock<Regex> = OnceLock::new();
    // Hằng `SPACED_PATH` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `SPACED_PATH` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static SPACED_PATH: OnceLock<Regex> = OnceLock::new();
    // Hằng `AUTH` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `AUTH` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    static AUTH: OnceLock<Regex> = OnceLock::new();
    let ansi = ANSI.get_or_init(|| Regex::new(r"\x1b(?:\[[0-?]*[ -/]*[@-~]|\][^\x07\x1b]*(?:\x07|\x1b\\)|[PX^_][^\x1b]*\x1b\\|[ -/]*[0-~])").unwrap());
    let clean = ansi.replace_all(text, "");
    let auth = AUTH.get_or_init(|| {
        Regex::new(r"(?i)\b(?:authorization|token)\s*[:=]\s*bearer\s+[\s\S]+").unwrap()
    });
    let auth_changed = auth.is_match(&clean);
    let clean = auth.replace_all(&clean, "authorization=*** ");
    let labeled = LABELED.get_or_init(|| Regex::new(r#"(?i)\b(api[_ -]?key|access[_ -]?token|token|password|passwd|secret)\s*[:=]\s*(?:"((?:\\.|[^"\\])*)"|'([^']*)'|([\s\S]+))"#).unwrap());
    let mut result = labeled
        .replace_all(&clean, |c: &Captures<'_>| {
            let whole = c.get(0).unwrap().as_str();
            let value_match = c.get(2).or_else(|| c.get(3)).or_else(|| c.get(4)).unwrap();
            let value = value_match.as_str();
            if value.is_empty() {
                return whole.to_owned();
            }
            let offset = value_match.start() - c.get(0).unwrap().start();
            let prefix = &whole[..offset];
            let suffix = &whole[offset + value.len()..];
            let replacement = if c[1]
                .to_ascii_lowercase()
                .replace(['_', ' '], "-")
                .contains("api-key")
            {
                api_key_mask(value)
            } else {
                format!("{}***", value.chars().next().unwrap())
            };
            format!("{prefix}{replacement}{suffix}")
        })
        .into_owned();
    let email = EMAIL.get_or_init(|| {
        Regex::new(r"[A-Za-z0-9.!#$%&'*+/=?^_`{|}~-]+@[A-Za-z0-9.-]+\.[A-Za-z]{2,}").unwrap()
    });
    result = email
        .replace_all(&result, |c: &Captures<'_>| {
            let (local, domain) = c[0].split_once('@').unwrap();
            let visible: String = if local.chars().count() > 2 {
                local.chars().take(2).collect()
            } else {
                String::new()
            };
            format!("{visible}***@{domain}")
        })
        .into_owned();
    let spaced_path = SPACED_PATH.get_or_init(|| {
        Regex::new(r#"(?:[A-Za-z]:\\+|/)(?:[^"'<>|/\\:\r\n]+(?:/+|\\+))+[^"'<>|/\\,;:\r\n]+"#)
            .unwrap()
    });
    // An unquoted path has no reliable end boundary. Discard the remaining
    // event rather than risk retaining a continuation after punctuation or newline.
    if let Some(found) = spaced_path.find_iter(&result).find(|found| {
        let before = &result[..found.start()];
        !before.ends_with(['"', '\'', '/'])
            && !(before.ends_with(':') && result[found.start()..].starts_with("//"))
            && !before.ends_with("***")
            && !before
                .split_whitespace()
                .next_back()
                .is_some_and(|s| s.contains("://"))
    }) {
        let start = found.start();
        result.truncate(start);
        result.push_str("***");
    }
    let path_source = result.clone();
    result = spaced_path
        .replace_all(&path_source, |c: &Captures<'_>| {
            let found = c.get(0).unwrap();
            let before = &path_source[..found.start()];
            if before.ends_with("***")
                || before.ends_with('/')
                || (before.ends_with(':') && path_source[found.start()..].starts_with("//"))
                || before
                    .split_whitespace()
                    .next_back()
                    .is_some_and(|s| s.contains("://"))
            {
                return found.as_str().to_owned();
            }
            let value = &c[0];
            let i = value.rfind(['/', '\\']).unwrap();
            if before.ends_with('"') || before.ends_with('\'') {
                format!("***{}", &value[i..])
            } else {
                "***".to_owned()
            }
        })
        .into_owned();
    let path = PATH.get_or_init(|| {
        Regex::new(r#"(?:[A-Za-z]:\\+|/)(?:[^\s"'<>|/\\:]+(?:/+|\\+))*[^\s"'<>|/\\,;:]+"#).unwrap()
    });
    let path_input = result.clone();
    result = path
        .replace_all(&path_input, |c: &Captures<'_>| {
            let found = c.get(0).unwrap();
            let before = &path_input[..found.start()];
            if before.ends_with("***")
                || before.ends_with('/')
                || before
                    .split_whitespace()
                    .next_back()
                    .is_some_and(|s| s.contains("://"))
            {
                return found.as_str().to_owned();
            }
            let value = &c[0];
            let i = value.rfind(['/', '\\']).unwrap();
            format!("***{}", &value[i..])
        })
        .into_owned();
    let phone = PHONE.get_or_init(|| Regex::new(r"\+?[0-9][0-9 ()-]{6,}[0-9]").unwrap());
    result = phone
        .replace_all(&result, |c: &Captures<'_>| {
            let digits: String = c[0].chars().filter(char::is_ascii_digit).collect();
            if digits.len() < 7 {
                return c[0].to_owned();
            }
            format!(
                "{}{}",
                "*".repeat(digits.len() - 4),
                &digits[digits.len() - 4..]
            )
        })
        .into_owned();
    if result == clean && !auth_changed {
        text.to_owned()
    } else {
        result
    }
}

// Kiểu `Fields` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Fields` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[derive(Default)]
struct Fields(String);
// Khối `impl` liên kết hành vi của `Fields` với các trait hoặc method được khai báo bên trong.
impl Visit for Fields {
    // Hàm `record_debug` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `record_debug` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn record_debug(&mut self, field: &Field, value: &dyn fmt::Debug) {
        if !self.0.is_empty() {
            self.0.push(' ');
        }
        if field.name() == "message" {
            let _ = write!(self.0, "{value:?}");
        } else {
            let name = field.name().to_ascii_lowercase().replace(['_', ' '], "-");
            if matches!(
                name.as_str(),
                "api-key" | "access-token" | "token" | "password" | "passwd" | "secret"
            ) {
                let rendered = format!("{value:?}");
                let unquoted = rendered
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .unwrap_or(&rendered);
                let replacement = if unquoted.is_empty() {
                    String::new()
                } else if name == "api-key" {
                    api_key_mask(unquoted)
                } else {
                    format!("{}***", unquoted.chars().next().unwrap())
                };
                let _ = write!(self.0, "{}=\"{}\"", field.name(), replacement);
            } else if matches!(
                name.as_str(),
                "path"
                    | "input-path"
                    | "file-path"
                    | "image-path"
                    | "unc-path"
                    | "phone"
                    | "short-phone"
                    | "phone-number"
            ) {
                let rendered = format!("{value:?}");
                let raw = rendered
                    .strip_prefix('"')
                    .and_then(|s| s.strip_suffix('"'))
                    .unwrap_or(&rendered);
                let replacement =
                    if matches!(name.as_str(), "phone" | "short-phone" | "phone-number") {
                        let digits: String = raw.chars().filter(char::is_ascii_digit).collect();
                        if digits.len() <= 4 {
                            "*".repeat(digits.len())
                        } else {
                            format!(
                                "{}{}",
                                "*".repeat(digits.len() - 4),
                                &digits[digits.len() - 4..]
                            )
                        }
                    } else if let Some(i) = raw.rfind(['/', '\\']) {
                        format!("***{}", &raw[i..])
                    } else {
                        "***".to_owned()
                    };
                let _ = write!(self.0, "{}=\"{}\"", field.name(), replacement);
            } else {
                let _ = write!(self.0, "{}={value:?}", field.name());
            }
        }
    }
}

// Hàm `format_event` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `format_event` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn format_event(
    timestamp: &str,
    level: &tracing::Level,
    module: &str,
    file: &str,
    line: u32,
    message: &str,
    color: bool,
) -> String {
    let name = match level {
        &tracing::Level::ERROR => "ERROR",
        &tracing::Level::WARN => "WARN",
        &tracing::Level::INFO => "INFO",
        &tracing::Level::DEBUG => "DEBUG",
        _ => "TRACE",
    };
    let level = if color {
        let code = match name {
            "ERROR" => 31,
            "WARN" => 33,
            "INFO" => 32,
            "DEBUG" => 34,
            _ => 35,
        };
        format!("\x1b[{code}m{name}\x1b[0m")
    } else {
        name.to_owned()
    };
    // Handle either platform's source path separator.
    let basename = file.rsplit(['/', '\\']).next().unwrap_or(file);
    let sanitize = |text: &str| -> String {
        text.chars()
            .flat_map(|c| {
                if c.is_control() {
                    c.escape_default().collect::<String>()
                } else {
                    c.to_string()
                }
                .chars()
                .collect::<Vec<_>>()
            })
            .collect()
    };
    format!(
        "{} {} {level} {}:{line} {}\n",
        sanitize(timestamp),
        sanitize(module),
        sanitize(basename),
        sanitize(message)
    )
}

// Kiểu `LogLayer` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `LogLayer` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct LogLayer {
    file: Option<Mutex<RollingFile>>,
    console: Mutex<Box<dyn Write + Send>>,
    color: bool,
}
// Khối `impl` liên kết hành vi của `LogLayer` với các trait hoặc method được khai báo bên trong.
impl LogLayer {
    // Hàm `from_file_result` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `from_file_result` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn from_file_result(file: io::Result<RollingFile>) -> (Self, Option<io::Error>) {
        let (file, error) = match file {
            Ok(file) => (Some(Mutex::new(file)), None),
            Err(error) => (None, Some(error)),
        };
        (
            Self {
                file,
                console: Mutex::new(Box::new(io::stderr())),
                color: io::stderr().is_terminal(),
            },
            error,
        )
    }
}
// Hàm `project_module` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `project_module` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn project_module(module: &str) -> bool {
    matches!(
        module.split("::").next(),
        Some("bill_ocr" | "bills" | "components" | "ocr" | "models" | "app_assets")
    )
}

// Kiểu `SpanFields` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `SpanFields` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct SpanFields(String);

impl<S: Subscriber + for<'a> LookupSpan<'a>> Layer<S> for LogLayer {
    // Hàm `on_new_span` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `on_new_span` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn on_new_span(&self, attrs: &Attributes<'_>, id: &Id, ctx: Context<'_, S>) {
        let mut fields = Fields::default();
        attrs.record(&mut fields);
        if let Some(span) = ctx.span(id) {
            span.extensions_mut().insert(SpanFields(mask(&fields.0)));
        }
    }

    // Hàm `on_record` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `on_record` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn on_record(&self, id: &Id, values: &Record<'_>, ctx: Context<'_, S>) {
        let mut fields = Fields::default();
        values.record(&mut fields);
        if let Some(span) = ctx.span(id) {
            let mut extensions = span.extensions_mut();
            if let Some(stored) = extensions.get_mut::<SpanFields>() {
                if !stored.0.is_empty() && !fields.0.is_empty() {
                    stored.0.push(' ');
                }
                stored.0.push_str(&mask(&fields.0));
            }
        }
    }

    // Hàm `on_event` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `on_event` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn on_event(&self, event: &Event<'_>, ctx: Context<'_, S>) {
        let normalized = event.normalized_metadata();
        let metadata = normalized.as_ref().unwrap_or_else(|| event.metadata());
        if !project_module(metadata.module_path().unwrap_or(metadata.target())) {
            return;
        }
        let mut fields = Fields::default();
        event.record(&mut fields);
        let mut masked = String::new();
        if let Some(scope) = ctx.event_scope(event) {
            for span in scope.from_root() {
                let extensions = span.extensions();
                if let Some(stored) = extensions.get::<SpanFields>() {
                    if !stored.0.is_empty() {
                        if !masked.is_empty() {
                            masked.push(' ');
                        }
                        masked.push_str(&stored.0);
                    }
                }
            }
        }
        if !masked.is_empty() && !fields.0.is_empty() {
            masked.push(' ');
        }
        masked.push_str(&mask(&fields.0));
        let timestamp = Local::now().format("%Y-%m-%d %H:%M:%S%.3f").to_string();
        let make = |color| {
            format_event(
                &timestamp,
                metadata.level(),
                metadata.module_path().unwrap_or(metadata.target()),
                metadata.file().unwrap_or("?"),
                metadata.line().unwrap_or(0),
                &masked,
                color,
            )
        };
        let console = make(self.color);
        let console_result = self
            .console
            .lock()
            .map_err(|_| io::Error::other("console lock poisoned"))
            .and_then(|mut writer| writer.write_all(console.as_bytes()));
        if let Err(error) = console_result {
            // There is no reliable reporting channel when stderr itself fails.
            let _ = writeln!(io::stdout(), "logging console failure: {error}");
        }
        if let Some(file) = &self.file {
            let plain = make(false);
            let result = file
                .lock()
                .map_err(|_| io::Error::other("log file lock poisoned"))
                .and_then(|mut file| file.write_event(plain.as_bytes()));
            if let Err(error) = result {
                let _ = writeln!(io::stderr(), "logging file failure: {error}");
            }
        }
    }
}

// Kiểu `RollingFile` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `RollingFile` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct RollingFile {
    dir: PathBuf,
    max: u64,
    file: File,
    path: PathBuf,
    stem: String,
    size: u64,
    failed: bool,
}
// Khối `impl` liên kết hành vi của `RollingFile` với các trait hoặc method được khai báo bên trong.
impl RollingFile {
    // Hàm `open` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `open` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn open(dir: PathBuf, max: u64, executable: &Path) -> io::Result<Self> {
        fs::create_dir_all(&dir)?;
        let stem = executable
            .file_stem()
            .and_then(|s| s.to_str())
            .filter(|s| !s.is_empty())
            .ok_or_else(|| io::Error::other("invalid executable name"))?
            .to_owned();
        let (path, file) = Self::create_log(&dir, &stem)?;
        let rolling = Self {
            dir,
            max,
            file,
            path,
            stem,
            size: 0,
            failed: false,
        };
        let legacy = rolling.dir.join("active.log");
        if legacy.exists() {
            rolling.archive(&legacy)?;
        }
        rolling.archive_excess()?;
        Ok(rolling)
    }
    // Hàm `create_log` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `create_log` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn create_log(dir: &Path, stem: &str) -> io::Result<(PathBuf, File)> {
        let stamp = Local::now().format("%Y%m%d-%H%M%S-%9f").to_string();
        Self::create_log_at(dir, stem, &stamp)
    }
    // Hàm `create_log_at` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `create_log_at` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn create_log_at(dir: &Path, stem: &str, stamp: &str) -> io::Result<(PathBuf, File)> {
        for n in 0..u32::MAX {
            let path = dir.join(format!("{stem}-{stamp}-{n:010}.log"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((path, file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("log name space exhausted"))
    }
    // Hàm `write_event` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `write_event` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn write_event(&mut self, event: &[u8]) -> io::Result<()> {
        self.write_event_with(event, |file, event| {
            file.write_all(event)?;
            file.flush()
        })
    }
    // Hàm `write_event_with` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `write_event_with` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn write_event_with(
        &mut self,
        event: &[u8],
        write: impl FnOnce(&mut File, &[u8]) -> io::Result<()>,
    ) -> io::Result<()> {
        if self.failed {
            return Err(io::Error::other(
                "file logging disabled after an I/O failure",
            ));
        }
        if event.len() as u64 > self.max {
            return Err(io::Error::other(format!(
                "event exceeds {} bytes; written to console only",
                self.max
            )));
        }
        let result = (|| {
            if self.size > 0 && self.size + event.len() as u64 > self.max {
                self.rotate()?;
            }
            write(&mut self.file, event)?;
            self.size += event.len() as u64;
            Ok(())
        })();
        if result.is_err() {
            self.failed = true;
        }
        result
    }
    // Hàm `rotate` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `rotate` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn rotate(&mut self) -> io::Result<()> {
        self.file.sync_all()?;
        let (path, file) = Self::create_log(&self.dir, &self.stem)?;
        self.file = file;
        self.path = path;
        self.size = 0;
        self.archive_excess()
    }
    // Hàm `new_unique` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `new_unique` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn new_unique(&self, extension: &str) -> io::Result<(PathBuf, File)> {
        let stamp = Local::now().format("%Y%m%d%H%M%S%3f");
        for n in 0..u32::MAX {
            let path = self.dir.join(format!("{stamp}-{n:010}.{extension}"));
            match OpenOptions::new().write(true).create_new(true).open(&path) {
                Ok(file) => return Ok((path, file)),
                Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                Err(error) => return Err(error),
            }
        }
        Err(io::Error::other("log name space exhausted"))
    }
    // Hàm `archive_excess` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `archive_excess` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn archive_excess(&self) -> io::Result<()> {
        let mut backups = Vec::new();
        for entry in fs::read_dir(&self.dir)? {
            let entry = entry?;
            let path = entry.path();
            if path == self.path || !entry.file_type()?.is_file() {
                continue;
            }
            let Some(name) = entry.file_name().to_str().map(str::to_owned) else {
                continue;
            };
            let legacy = name
                .strip_suffix(".log")
                .and_then(|s| s.split_once('-'))
                .is_some_and(|(stamp, n)| {
                    stamp.len() == 17
                        && n.len() == 10
                        && stamp.bytes().all(|b| b.is_ascii_digit())
                        && n.bytes().all(|b| b.is_ascii_digit())
                });
            let modern = name
                .strip_prefix(&format!("{}-", self.stem))
                .and_then(|s| s.strip_suffix(".log"))
                .is_some_and(|s| {
                    let parts: Vec<_> = s.split('-').collect();
                    parts.len() == 4
                        && [8, 6, 9, 10].iter().zip(&parts).all(|(len, part)| {
                            part.len() == *len && part.bytes().all(|b| b.is_ascii_digit())
                        })
                });
            if legacy || modern {
                backups.push((entry.metadata()?.modified()?, path));
            }
        }
        backups.sort();
        for (_, path) in backups
            .iter()
            .take(backups.len().saturating_sub(RAW_FILES - 1))
        {
            self.archive(path)?;
        }
        Ok(())
    }
    // Hàm `archive` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `archive` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn archive(&self, path: &Path) -> io::Result<()> {
        let name = path
            .file_name()
            .ok_or_else(|| io::Error::other("missing log filename"))?
            .to_string_lossy();
        let (temp, file) = self.new_unique("tmp")?;
        let result = (|| -> io::Result<()> {
            let mut zip = zip::ZipWriter::new(file);
            zip.start_file(
                name.as_ref(),
                zip::write::SimpleFileOptions::default()
                    .compression_method(zip::CompressionMethod::Deflated),
            )?;
            io::copy(&mut File::open(path)?, &mut zip)?;
            zip.finish()?.sync_all()?;
            let stem = temp
                .file_stem()
                .ok_or_else(|| io::Error::other("missing archive name"))?
                .to_string_lossy();
            let mut published = false;
            for n in 0..u32::MAX {
                match fs::hard_link(&temp, self.dir.join(format!("{stem}-{n:010}.zip"))) {
                    Ok(()) => {
                        published = true;
                        break;
                    }
                    Err(error) if error.kind() == io::ErrorKind::AlreadyExists => continue,
                    Err(error) => return Err(error),
                }
            }
            if !published {
                return Err(io::Error::other("archive name space exhausted"));
            }
            fs::remove_file(&temp)?;
            fs::remove_file(path)?;
            Ok(())
        })();
        if result.is_err() {
            let _ = fs::remove_file(&temp);
        }
        result
    }
}

// Module `tests` được tách riêng để gom một capability và được module cha sử dụng tại public boundary.
#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;

    // Hàm `both_subscriber_sinks_receive_masked_fields` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `both_subscriber_sinks_receive_masked_fields` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn both_subscriber_sinks_receive_masked_fields() {
        use std::sync::Arc;
        // Kiểu `Capture` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
        // Usage: khởi tạo `Capture` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
        // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
        struct Capture(Arc<Mutex<Vec<u8>>>);
        // Khối `impl` liên kết hành vi của `Capture` với các trait hoặc method được khai báo bên trong.
        impl Write for Capture {
            // Hàm `write` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `write` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            // Hàm `flush` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `flush` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let mut layer = LogLayer::from_file_result(RollingFile::open(
            dir.path().to_owned(),
            4096,
            Path::new("bill-ocr.exe"),
        ))
        .0;
        let log_path = layer.file.as_ref().unwrap().lock().unwrap().path.clone();
        let capture = Arc::new(Mutex::new(Vec::new()));
        layer.console = Mutex::new(Box::new(Capture(capture.clone())));
        layer.color = true;
        let subscriber = tracing_subscriber::registry()
            .with(EnvFilter::new("trace"))
            .with(layer);
        // Kiểu `Nested` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
        // Usage: khởi tạo `Nested` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
        // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
        #[derive(Debug)]
        struct Nested {
            password: &'static str,
            token: &'static str,
        }
        tracing::subscriber::with_default(subscriber, || {
            let parent = tracing::info_span!(
                "parent",
                password = "parentsecret",
                token = tracing::field::Empty
            );
            let _guard = parent.enter();
            parent.record("token", "renewedsecret");
            let child = tracing::info_span!("child", email = "span@example.com");
            let _guard = child.enter();
            let nested = Nested {
                password: "nestedsecret",
                token: "nestedtoken",
            };
            // Explicit reads avoid treating test fixture fields as unused.
            assert_eq!(nested.password, "nestedsecret");
            assert_eq!(nested.token, "nestedtoken");
            tracing::debug!(password = %"secret with spaces", email = "alice@example.com", nested = ?nested,
                path = ?"C:\\Users\\private folder\\bill.jpg", phone = "+1 202 555 0199",
                short_phone = "123", input_path = %"private folder/invoice file.txt", unc_path = %r"\\server\private\file.txt",
                api_key = "longsecretprefix-abcdef",
                "ordinary message bob@example.com carol@example.com");
            tracing::info!("token=ab\x1b]0;title\x07cdef password=\"long quoted value\"");
            tracing::info!("file C:\\Users\\Jane Doe\\invoice.jpg");
            tracing::info!("file \"C:\\Users\\Jane Doe\\invoice.jpg\"");
            tracing::info!("token=Bearer hiddenbearervalue bearercontinuation\nmorebearersecret");
            tracing::info!("Authorization: Bearer hiddentokenvalue authcontinuation");
            tracing::info!("password=alpha betapassword rest");
            tracing::info!("token=alpha betatoken rest");
            tracing::info!("password=alpha\nmultilinepassword");
            tracing::info!("token=alpha\nmultilinetoken");
            tracing::info!("file C:\\Users\\Jane Doe\\invoice.jpg confidential trailing path text");
            tracing::info!("file C:\\Users\\Jane Doe\\invoice.jpg: coloncontinuation");
            tracing::info!("file C:\\Users\\Jane Doe\\invoice.jpg, commacontinuation");
            tracing::info!("file C:\\Users\\Jane Doe\\invoice.jpg\nnewlinecontinuation");
            tracing::info!("path:C:\\Users\\Jane Doe\\invoice.jpg: colonpathcontinuation");
            tracing::info!("path:/home/Jane Doe/invoice.jpg unixpathcontinuation");
        });
        let console = String::from_utf8(capture.lock().unwrap().clone()).unwrap();
        let file = fs::read_to_string(log_path).unwrap();
        for output in [&console, &file] {
            assert!(!output.contains("secret"));
            assert!(!output.contains("alice@example.com"));
            assert!(output.contains("password=\"s***\""));
            assert!(output.contains("al***@example.com"));
            assert!(output.contains("ordinary message"));
            for secret in [
                "parentsecret",
                "renewedsecret",
                "nestedsecret",
                "nestedtoken",
                "Jane Doe",
                "hiddenbearervalue",
                "hiddentokenvalue",
                "bearercontinuation",
                "morebearersecret",
                "authcontinuation",
                "confidential trailing path text",
                "coloncontinuation",
                "commacontinuation",
                "newlinecontinuation",
                "colonpathcontinuation",
                "unixpathcontinuation",
                "Doe/invoice.jpg",
                "betapassword",
                "betatoken",
                "multilinepassword",
                "multilinetoken",
                "span@example.com",
                "bob@example.com",
                "carol@example.com",
                "abcdef",
                "with spaces",
                "quoted value",
                "private",
                "202 555",
            ] {
                assert!(!output.contains(secret), "leaked {secret}: {output}");
            }
            assert!(output.contains("sp***@example.com"));
            assert!(output.contains("bo***@example.com"));
            assert!(output.contains("ca***@example.com"));
            assert!(output.contains("token=a***"));
            assert!(output.contains("short_phone=\"***\""));
            assert!(output.contains("input_path=\"***/invoice file.txt\""));
            assert!(output.contains("api_key=\"***\""));
            assert!(!output.contains("longsecretprefix"));
            assert!(!output.contains("server"));
        }
        assert!(console.contains('\x1b'));
        assert!(!file.contains('\x1b'));
    }

    // Hàm `masks_root_paths_without_damaging_urls_or_prose` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `masks_root_paths_without_damaging_urls_or_prose` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn masks_root_paths_without_damaging_urls_or_prose() {
        assert_eq!(mask("file /invoice.jpg"), "file ***/invoice.jpg");
        assert_eq!(mask("path:/invoice.jpg"), "path:***/invoice.jpg");
        assert_eq!(mask(r"file C:\invoice.jpg"), r"file ***\invoice.jpg");
        assert_eq!(
            mask("normal words and https://example.com/path/to/page"),
            "normal words and https://example.com/path/to/page"
        );
        assert_eq!(api_key_mask("sk-abcdef"), "sk-***");
        assert_eq!(api_key_mask("longsecretprefix-abcdef"), "***");
        assert_eq!(api_key_mask("12345-abcdef"), "***");
    }

    // Hàm `masks_identifiable_values` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `masks_identifiable_values` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn masks_identifiable_values() {
        let text = mask(
            "alice@example.com +1 202 555 0199 \"/home/user/bill.png\" \"C:\\Users\\person\\bill.jpg\" api_key=\"sk-abcdef\" token=\"abcdef\" password=\"secret\" ordinary text",
        );
        assert!(text.contains("al***@example.com"));
        assert!(text.contains("*******0199"));
        assert!(text.contains("***/bill.png"));
        assert!(text.contains("***\\bill.jpg"));
        assert!(text.contains("api_key=\"sk-***\""));
        assert!(text.contains("token=\"a***\""));
        assert!(text.contains("password=\"s***\""));
        assert!(text.contains("ordinary text"));
    }

    // Hàm `formatting_and_level_only_color` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `formatting_and_level_only_color` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn formatting_and_level_only_color() {
        let plain = format_event(
            "2026-12-17 01:02:03.123",
            &tracing::Level::WARN,
            "a::b",
            "C:\\src\\main.rs",
            42,
            "hello",
            false,
        );
        assert_eq!(
            plain,
            "2026-12-17 01:02:03.123 a::b WARN main.rs:42 hello\n"
        );
        let colored = format_event(
            "t",
            &tracing::Level::WARN,
            "m",
            "/src/f.rs",
            1,
            "hello",
            true,
        );
        assert_eq!(colored, "t m \x1b[33mWARN\x1b[0m f.rs:1 hello\n");
        assert!(!plain.contains('\x1b'));
    }
    // Hàm `resolves_paths_independently_of_cwd` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `resolves_paths_independently_of_cwd` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn resolves_paths_independently_of_cwd() {
        assert_eq!(
            log_dir(true, Path::new("/workspace"), Path::new("/app/bin/app")).unwrap(),
            Path::new("/workspace/logs")
        );
        assert_eq!(
            log_dir(false, Path::new("/workspace"), Path::new("/app/bin/app")).unwrap(),
            Path::new("/app/bin/logs")
        );
    }
    // Hàm `rotates_archives_and_restarts_without_overwrite` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `rotates_archives_and_restarts_without_overwrite` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn rotates_archives_and_restarts_without_overwrite() {
        let dir = tempfile::tempdir().unwrap();
        for cycle in 0..2 {
            let mut file =
                RollingFile::open(dir.path().to_owned(), 8, Path::new("bill-ocr.exe")).unwrap();
            for n in 0..8 {
                file.write_event(format!("{cycle}{n}xx\n").as_bytes())
                    .unwrap();
            }
        }
        let entries = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .collect::<Vec<_>>();
        assert_eq!(
            entries
                .iter()
                .filter(|p| p.extension().is_some_and(|e| e == "log"))
                .count(),
            5
        );
        let archives = entries
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "zip"))
            .collect::<Vec<_>>();
        assert!(!archives.is_empty());
        let mut contents = Vec::new();
        for path in archives {
            let mut zip = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
            assert_eq!(zip.len(), 1);
            let mut text = String::new();
            zip.by_index(0).unwrap().read_to_string(&mut text).unwrap();
            contents.push(text);
        }
        for path in entries
            .iter()
            .filter(|p| p.extension().is_some_and(|e| e == "log"))
        {
            assert!(fs::metadata(path).unwrap().len() <= 8);
            contents.push(fs::read_to_string(path).unwrap());
        }
        for cycle in 0..2 {
            for n in 0..8 {
                let expected = format!("{cycle}{n}xx\n");
                assert_eq!(
                    contents.iter().filter(|s| *s == &expected).count(),
                    1,
                    "{expected}"
                );
            }
        }
    }
    // Hàm `names_collisions_and_legacy_migration` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `names_collisions_and_legacy_migration` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn names_collisions_and_legacy_migration() {
        let dir = tempfile::tempdir().unwrap();
        let stamp = "20261217-123456-123456789";
        let (first, _) = RollingFile::create_log_at(dir.path(), "bill-ocr", stamp).unwrap();
        let (second, _) = RollingFile::create_log_at(dir.path(), "bill-ocr", stamp).unwrap();
        assert_eq!(
            first.file_name().unwrap(),
            "bill-ocr-20261217-123456-123456789-0000000000.log"
        );
        assert_eq!(
            second.file_name().unwrap(),
            "bill-ocr-20261217-123456-123456789-0000000001.log"
        );
        fs::write(dir.path().join("active.log"), b"legacy active").unwrap();
        fs::write(
            dir.path().join("20200101000000000-0000000000.log"),
            b"legacy backup",
        )
        .unwrap();
        fs::write(dir.path().join("unrelated.log"), b"unrelated").unwrap();
        let file = RollingFile::open(dir.path().to_owned(), 8, Path::new("bill-ocr.exe")).unwrap();
        let name = file.path.file_name().unwrap().to_str().unwrap();
        assert!(
            Regex::new(r"^bill-ocr-\d{8}-\d{6}-\d{9}-\d{10}\.log$")
                .unwrap()
                .is_match(name)
        );
        let timestamp = &name["bill-ocr-".len().."bill-ocr-".len() + 25];
        let created = chrono::NaiveDateTime::parse_from_str(timestamp, "%Y%m%d-%H%M%S-%f").unwrap();
        assert!((Local::now().naive_local() - created).num_seconds().abs() < 60);
        assert!(!dir.path().join("active.log").exists());
        assert_eq!(
            fs::read(dir.path().join("unrelated.log")).unwrap(),
            b"unrelated"
        );
        let archives: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "zip"))
            .collect();
        assert!(!archives.is_empty());
        let mut recovered = Vec::new();
        for path in archives {
            let mut zip = zip::ZipArchive::new(File::open(path).unwrap()).unwrap();
            zip.by_index(0)
                .unwrap()
                .read_to_end(&mut recovered)
                .unwrap();
        }
        assert!(
            recovered
                .windows(b"legacy active".len())
                .any(|s| s == b"legacy active")
        );
        assert_eq!(
            fs::read(dir.path().join("20200101000000000-0000000000.log")).unwrap(),
            b"legacy backup"
        );
    }
    // Hàm `full_log_is_preserved_in_one_archive` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `full_log_is_preserved_in_one_archive` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn full_log_is_preserved_in_one_archive() {
        let dir = tempfile::tempdir().unwrap();
        let file =
            RollingFile::open(dir.path().to_owned(), MAX_BYTES, Path::new("bill-ocr.exe")).unwrap();
        let source = dir.path().join("source.log");
        let mut state = 0x12345678u32;
        let bytes: Vec<u8> = (0..MAX_BYTES)
            .map(|_| {
                state ^= state << 13;
                state ^= state >> 17;
                state ^= state << 5;
                state as u8
            })
            .collect();
        fs::write(&source, &bytes).unwrap();
        file.archive(&source).unwrap();
        assert!(!source.exists());
        let archives: Vec<_> = fs::read_dir(dir.path())
            .unwrap()
            .map(|e| e.unwrap().path())
            .filter(|p| p.extension().is_some_and(|e| e == "zip"))
            .collect();
        assert_eq!(archives.len(), 1);
        let mut zip = zip::ZipArchive::new(File::open(&archives[0]).unwrap()).unwrap();
        assert_eq!(zip.len(), 1);
        let mut entry = zip.by_index(0).unwrap();
        assert_eq!(entry.name(), "source.log");
        let mut data = Vec::new();
        entry.read_to_end(&mut data).unwrap();
        assert_eq!(data, bytes);
    }
    // Hàm `oversized_event_is_explicitly_rejected_without_changing_file` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `oversized_event_is_explicitly_rejected_without_changing_file` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn oversized_event_is_explicitly_rejected_without_changing_file() {
        let dir = tempfile::tempdir().unwrap();
        let mut file =
            RollingFile::open(dir.path().to_owned(), 4, Path::new("bill-ocr.exe")).unwrap();
        file.write_event(b"ok\n").unwrap();
        let error = file.write_event(b"12345").unwrap_err();
        assert!(error.to_string().contains("console only"));
        assert_eq!(fs::read(&file.path).unwrap(), b"ok\n");
    }
    // Hàm `failure_after_partial_write_disables_future_writes` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `failure_after_partial_write_disables_future_writes` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn failure_after_partial_write_disables_future_writes() {
        let dir = tempfile::tempdir().unwrap();
        let mut file =
            RollingFile::open(dir.path().to_owned(), 8, Path::new("bill-ocr.exe")).unwrap();
        let err = file
            .write_event_with(b"123456", |file, bytes| {
                file.write_all(&bytes[..3])?;
                Err(io::Error::other("injected partial write"))
            })
            .unwrap_err();
        assert!(err.to_string().contains("injected"));
        assert!(
            file.write_event(b"abcdef")
                .unwrap_err()
                .to_string()
                .contains("disabled")
        );
        assert_eq!(fs::read(&file.path).unwrap(), b"123");
    }
    // Hàm `failed_file_setup_preserves_console_logging` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `failed_file_setup_preserves_console_logging` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn failed_file_setup_preserves_console_logging() {
        use std::sync::Arc;
        // Kiểu `Capture` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
        // Usage: khởi tạo `Capture` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
        // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
        struct Capture(Arc<Mutex<Vec<u8>>>);
        // Khối `impl` liên kết hành vi của `Capture` với các trait hoặc method được khai báo bên trong.
        impl Write for Capture {
            // Hàm `write` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `write` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            fn write(&mut self, bytes: &[u8]) -> io::Result<usize> {
                self.0.lock().unwrap().extend_from_slice(bytes);
                Ok(bytes.len())
            }
            // Hàm `flush` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
            // Usage: gọi `flush` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
            // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
            fn flush(&mut self) -> io::Result<()> {
                Ok(())
            }
        }
        let dir = tempfile::tempdir().unwrap();
        let blocked = dir.path().join("not-a-directory");
        fs::write(&blocked, b"file").unwrap();
        let (mut layer, failure) =
            LogLayer::from_file_result(RollingFile::open(blocked, 100, Path::new("bill-ocr.exe")));
        assert!(failure.is_some());
        assert!(layer.file.is_none());
        let output = Arc::new(Mutex::new(Vec::new()));
        layer.console = Mutex::new(Box::new(Capture(output.clone())));
        layer.color = false;
        let subscriber = tracing_subscriber::registry().with(layer);
        tracing::subscriber::with_default(subscriber, || tracing::warn!("console survives"));
        assert!(
            String::from_utf8(output.lock().unwrap().clone())
                .unwrap()
                .contains("console survives")
        );
    }
    // Hàm `project_filter_handles_native_and_bridged_events_before_writing` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `project_filter_handles_native_and_bridged_events_before_writing` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn project_filter_handles_native_and_bridged_events_before_writing() {
        let dir = tempfile::tempdir().unwrap();
        let log_dir = dir.path().join("logs");
        let file = RollingFile::open(log_dir.clone(), 4096, Path::new("bill-ocr.exe")).unwrap();
        let log_path = file.path.clone();
        assert!(log_path.exists());
        let subscriber = tracing_subscriber::registry()
            .with(EnvFilter::new("trace"))
            .with(LogLayer::from_file_result(Ok(file)).0);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!("native project event");
            tracing::info!(target: "foreign", "native event with project module");
            tracing_log::format_trace(
                &log::Record::builder()
                    .args(format_args!("bridged foreign event"))
                    .level(log::Level::Info)
                    .target("foreign::library")
                    .module_path(Some("foreign::library"))
                    .build(),
            )
            .unwrap();
            tracing_log::format_trace(
                &log::Record::builder()
                    .args(format_args!("bridged project event"))
                    .level(log::Level::Info)
                    .target("bills::example")
                    .module_path(Some("bills::example"))
                    .build(),
            )
            .unwrap();
            tracing_log::format_trace(
                &log::Record::builder()
                    .args(format_args!("bridged components event"))
                    .level(log::Level::Info)
                    .target("components::rte")
                    .module_path(Some("components::rte"))
                    .build(),
            )
            .unwrap();
            tracing_log::format_trace(
                &log::Record::builder()
                    .args(format_args!("spoofed prefix event"))
                    .level(log::Level::Info)
                    .target("components_extra::rte")
                    .module_path(Some("components_extra::rte"))
                    .build(),
            )
            .unwrap();
            let text = fs::read_to_string(&log_path).unwrap();
            assert!(text.contains("native project event"));
            assert!(text.contains("native event with project module"));
            assert!(text.contains("bridged project event"));
            assert!(text.contains("log.module_path=\"bills::example\""));
            assert!(text.contains("bridged components event"));
            assert!(text.contains("log.module_path=\"components::rte\""));
            assert!(!text.contains("bridged foreign event"));
            assert!(!text.contains("spoofed prefix event"));
        });
        assert!(!project_module("foreign::bill_ocr"));
        for name in [
            "bill_ocr",
            "bills",
            "components",
            "components::rte",
            "ocr",
            "models",
            "app_assets",
        ] {
            assert!(project_module(name));
        }
        for name in ["components_extra", "components_extra::rte"] {
            assert!(!project_module(name));
        }
    }

    // Hàm `actual_events_are_filtered_and_control_characters_escaped` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `actual_events_are_filtered_and_control_characters_escaped` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    #[test]
    fn actual_events_are_filtered_and_control_characters_escaped() {
        let dir = tempfile::tempdir().unwrap();
        let file =
            RollingFile::open(dir.path().to_owned(), 4096, Path::new("bill-ocr.exe")).unwrap();
        let log_path = file.path.clone();
        let subscriber = tracing_subscriber::registry()
            .with(EnvFilter::new("warn"))
            .with(LogLayer::from_file_result(Ok(file)).0);
        tracing::subscriber::with_default(subscriber, || {
            tracing::info!("suppressed event");
            tracing::warn!("danger {}", "\x1b[31mred\x1b[0m\nnext");
        });
        let text = fs::read_to_string(log_path).unwrap();
        assert!(!text.contains("suppressed event"));
        assert!(text.contains("danger "));
        assert!(text.contains("\\u{1b}[31mred\\u{1b}[0m\\nnext"));
        assert!(!text.contains('\x1b'));
        assert_eq!(text.lines().count(), 1);
        let colored = format_event("t", &tracing::Level::WARN, "m", "f", 1, "\x1b[31mx\n", true);
        assert_eq!(colored.matches('\x1b').count(), 2);
        assert!(colored.contains("\\u{1b}[31mx\\n"));
    }
}
