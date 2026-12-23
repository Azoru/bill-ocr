//! Điểm vào của binary ứng dụng; khởi tạo logging rồi chuyển quyền cho app shell. Crate liên quan: `heroicons-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use serde_json::{Value, json};
use std::{
    env,
    error::Error,
    fs,
    io::{BufRead, BufReader, Read, Write},
    net::TcpStream,
    path::{Path, PathBuf},
    process::{Child, Command, Stdio},
    thread,
    time::{Duration, Instant},
};
use tungstenite::{Message, WebSocket, connect, stream::MaybeTlsStream};

// Hằng `SITE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `SITE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const SITE: &str = "https://heroicons.com/";
// Alias `Result` đặt tên miền cho một kiểu kỹ thuật để các hàm trong module dễ đọc và nhất quán hơn.
// Usage: dùng `Result` thay cho kiểu nền trong chữ ký hàm và các cấu trúc dữ liệu liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
type Result<T> = std::result::Result<T, Box<dyn Error>>;

// Kiểu `Browser` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Browser` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct Browser {
    child: Child,
    profile: PathBuf,
}
// Khối `impl` liên kết hành vi của `Browser` với các trait hoặc method được khai báo bên trong.
impl Drop for Browser {
    // Hàm `drop` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `drop` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
        let _ = fs::remove_dir_all(&self.profile);
    }
}

// Kiểu `Cdp` dùng để gom và quản lý dữ liệu liên quan đến capability của module.
// Usage: khởi tạo `Cdp` bằng constructor/default phù hợp, sau đó truyền reference hoặc handle cho các hàm xử lý liên quan.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
struct Cdp {
    socket: WebSocket<MaybeTlsStream<TcpStream>>,
    next: u64,
}
// Khối `impl` liên kết hành vi của `Cdp` với các trait hoặc method được khai báo bên trong.
impl Cdp {
    // Hàm `call` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `call` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn call(&mut self, method: &str, params: Value) -> Result<Value> {
        self.next += 1;
        let id = self.next;
        self.socket.send(Message::Text(
            json!({"id": id, "method": method, "params": params})
                .to_string()
                .into(),
        ))?;
        loop {
            let msg = self.socket.read()?;
            if !msg.is_text() {
                continue;
            }
            let value: Value = serde_json::from_str(msg.to_text()?)?;
            if value["id"] != id {
                continue;
            }
            if !value["error"].is_null() {
                return Err(format!("{method}: {}", value["error"]).into());
            }
            return Ok(value["result"].clone());
        }
    }
    // Hàm `eval` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
    // Usage: gọi `eval` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    fn eval(&mut self, expression: &str) -> Result<Value> {
        let value = self.call(
            "Runtime.evaluate",
            json!({"expression":expression,"returnByValue":true,"awaitPromise":true}),
        )?;
        if !value["exceptionDetails"].is_null() {
            return Err(format!("browser script: {}", value["exceptionDetails"]).into());
        }
        Ok(value["result"]["value"].clone())
    }
}

// Hàm `chrome_path` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `chrome_path` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn chrome_path() -> String {
    if cfg!(target_os = "macos") {
        "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome".into()
    } else if cfg!(target_os = "windows") {
        format!(
            "{}\\Google\\Chrome\\Application\\chrome.exe",
            env::var("PROGRAMFILES").unwrap_or_else(|_| "C:\\Program Files".into())
        )
    } else {
        "google-chrome".into()
    }
}

// Hàm `start` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `start` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn start(chrome: &str, url: &str) -> Result<(Browser, Cdp)> {
    let profile = env::temp_dir().join(format!(
        "heroicons-cli-{}-{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)?
            .as_nanos()
    ));
    fs::create_dir(&profile)?;
    let child = match Command::new(chrome)
        .args([
            "--headless=new",
            "--remote-debugging-port=0",
            "--no-first-run",
            "--disable-extensions",
            "--disable-background-networking",
        ])
        .arg(format!("--user-data-dir={}", profile.display()))
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
    {
        Ok(child) => child,
        Err(e) => {
            let _ = fs::remove_dir_all(&profile);
            return Err(e.into());
        }
    };
    let mut browser = Browser { child, profile };
    let deadline = Instant::now() + Duration::from_secs(30);
    let port = loop {
        if let Ok(text) = fs::read_to_string(browser.profile.join("DevToolsActivePort"))
            && let Some(port) = text.lines().next().and_then(|s| s.parse::<u16>().ok())
        {
            break port;
        }
        if browser.child.try_wait()?.is_some() {
            return Err("Chrome exited before starting DevTools".into());
        }
        if Instant::now() >= deadline {
            return Err("Timed out starting Chrome".into());
        }
        thread::sleep(Duration::from_millis(100));
    };
    let endpoint = loop {
        let mut stream = TcpStream::connect(("127.0.0.1", port))?;
        write!(
            stream,
            "GET /json HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        )?;
        stream.set_read_timeout(Some(Duration::from_secs(10)))?;
        let mut reader = BufReader::new(stream);
        let mut line = String::new();
        reader.read_line(&mut line)?;
        let mut length = None;
        loop {
            line.clear();
            if reader.read_line(&mut line)? == 0 {
                return Err("Unexpected end of DevTools headers".into());
            }
            if line == "\r\n" {
                break;
            }
            if let Some((name, value)) = line.split_once(':')
                && name.eq_ignore_ascii_case("content-length")
            {
                length = Some(value.trim().parse::<u64>()?);
            }
        }
        let mut body = String::new();
        reader
            .take(length.ok_or("Missing DevTools content length")?)
            .read_to_string(&mut body)?;
        let pages: Value = serde_json::from_str(&body)?;
        if let Some(ws) = pages
            .as_array()
            .and_then(|pages| pages.iter().find(|p| p["type"] == "page"))
            .and_then(|p| p["webSocketDebuggerUrl"].as_str())
        {
            break ws.to_owned();
        }
        if Instant::now() >= deadline {
            return Err("Timed out finding Chrome page".into());
        }
        thread::sleep(Duration::from_millis(100));
    };
    let (socket, _) = connect(endpoint)?;
    let mut cdp = Cdp { socket, next: 0 };
    let origin = url.split('/').take(3).collect::<Vec<_>>().join("/");
    cdp.call(
        "Browser.grantPermissions",
        json!({"origin":origin,"permissions":["clipboardReadWrite","clipboardSanitizedWrite"]}),
    )?;
    loop {
        let ready = cdp.eval("document.readyState === 'complete' && document.querySelectorAll('[role=tab]').length >= 4 && document.querySelectorAll('button[aria-haspopup=true][id$=\"-btn\"]').length > 0")?;
        if ready == true {
            break;
        }
        if Instant::now() >= deadline {
            return Err("Timed out waiting for icon controls".into());
        }
        thread::sleep(Duration::from_millis(100));
    }
    Ok((browser, cdp))
}

// Hàm `export` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `export` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn export(cdp: &mut Cdp, output: &Path) -> Result<()> {
    for variant in ["outline", "solid", "mini", "micro"] {
        let select = format!(
            "(async()=>{{const tab=[...document.querySelectorAll('[role=tab]')].find(e=>e.textContent.trim().toLowerCase()==={}); if(!tab) throw Error('variant missing'); if(tab.getAttribute('aria-selected')!=='true') tab.click(); const deadline=Date.now()+5000; while(tab.getAttribute('aria-selected')!=='true') {{ if(Date.now()>deadline) throw Error('variant selection timed out'); await new Promise(r=>setTimeout(r,10)); }} await new Promise(r=>requestAnimationFrame(()=>requestAnimationFrame(r))); return true}})()",
            serde_json::to_string(variant)?
        );
        cdp.eval(&select)?;
        let names = cdp.eval("[...document.querySelectorAll('button[aria-haspopup=true][id$=\"-btn\"]')].map(e=>e.id.slice(0,-4))")?;
        let names = names.as_array().ok_or("Icon list missing")?;
        if names.is_empty() {
            return Err(format!("No icons for {variant}").into());
        }
        let dir = output.join(variant);
        fs::create_dir_all(&dir)?;
        for name in names {
            let name = name.as_str().ok_or("Invalid icon name")?;
            if name.is_empty()
                || !name
                    .bytes()
                    .all(|c| c.is_ascii_lowercase() || c.is_ascii_digit() || c == b'-')
            {
                return Err(format!("Unsafe icon name: {name}").into());
            }
            let name_js = serde_json::to_string(name)?;
            let script = format!(
                r#"(async()=>{{
                // Hằng `name` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
                // Usage: đọc `name` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
                // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
                const name={name_js}, button=document.getElementById(name+'-btn');
                if(!button) throw Error('icon button missing: '+name);
                await navigator.clipboard.writeText('');
                // Hằng `deadline` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
                // Usage: đọc `deadline` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
                // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
                const deadline=Date.now()+5000; let item;
                while(!(item=document.getElementById(name+'-svg'))) {{
                    if(Date.now()>deadline) throw Error('Copy SVG control missing: '+name);
                    button.dispatchEvent(new MouseEvent('mouseover',{{bubbles:true}}));
                    await new Promise(r=>setTimeout(r,20));
                }}
                if(item.textContent.trim()!=='Copy SVG') throw Error('Unexpected copy control');
                item.click(); let text='';
                while(!text) {{ if(Date.now()>deadline) throw Error('Clipboard copy timed out: '+name); await new Promise(r=>setTimeout(r,10)); text=await navigator.clipboard.readText(); }}
                button.dispatchEvent(new MouseEvent('mouseout',{{bubbles:true,relatedTarget:document.body}}));
                return text;
            }})()"#
            );
            let value = cdp.eval(&script)?;
            let svg = value.as_str().ok_or("Clipboard is not text")?;
            if !svg.trim_start().starts_with("<svg") || !svg.contains("</svg>") {
                return Err(format!("Clipboard did not contain SVG for {variant}/{name}").into());
            }
            fs::write(dir.join(format!("{name}.svg")), svg)?;
        }
        println!("{variant}: {} icons", names.len());
    }
    Ok(())
}

// Hàm `run` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `run` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn run() -> Result<()> {
    let mut output = PathBuf::from("assets/icons");
    let mut chrome = chrome_path();
    let mut url = SITE.to_string();
    let mut args = env::args().skip(1);
    while let Some(arg) = args.next() {
        match arg.as_str() {
            "--output" => output = args.next().ok_or("--output requires a path")?.into(),
            "--chrome" => chrome = args.next().ok_or("--chrome requires a path")?,
            "--url" => url = args.next().ok_or("--url requires a URL")?,
            "--help" => {
                println!(
                    "Usage: cargo run -p heroicons-cli -- [--output DIR] [--chrome PATH] [--url URL]\nCopies SVGs using the website's Copy SVG control. Default output: assets/icons."
                );
                return Ok(());
            }
            _ => return Err(format!("Unknown argument: {arg}").into()),
        }
    }
    let (_browser, mut cdp) = start(&chrome, &url)?;
    export(&mut cdp, &output)
}
// Hàm `main` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `main` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
fn main() {
    if let Err(error) = run() {
        eprintln!("heroicons-cli: {error}");
        std::process::exit(1);
    }
}
