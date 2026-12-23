//! Các kiểm thử hợp đồng cho module tương ứng; kiểm tra đầu ra quan sát được thay vì triển khai nội bộ. Crate liên quan: `heroicons-cli`. Luồng liên kết chính: module này cung cấp dữ liệu hoặc hành vi cho các module gọi nó; các module UI gọi domain API thay vì chứa logic domain.
//!
//! Các API công khai được re-export ở boundary của crate khi cần; test module kiểm tra contract quan sát được.
use std::{
    fs,
    io::{Read, Write},
    net::TcpListener,
    path::PathBuf,
    process::Command,
    sync::{
        Arc,
        atomic::{AtomicBool, Ordering},
    },
    thread,
    time::{Duration, SystemTime, UNIX_EPOCH},
};

// Hằng `PAGE` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `PAGE` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const PAGE: &str = r#"<!doctype html><html><body>
<div role="tab">Outline</div><div role="tab">Solid</div><div role="tab">Mini</div><div role="tab">Micro</div>
<div id="icons"></div>
<script>
let variant='outline';
function render(){
  // Hằng `icons` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
  // Usage: đọc `icons` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
  // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
  const icons=document.querySelector('#icons'); icons.replaceChildren();
  for(const name of ['alpha','beta']) {
    // Hằng `group` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `group` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    const group=document.createElement('div');
    // Hằng `button` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
    // Usage: đọc `button` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
    // Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
    const button=document.createElement('button'); button.id=name+'-btn'; button.setAttribute('aria-haspopup','true');
    group.append(button);
    group.onmouseover=()=>{if(group.dataset.pending)return;group.dataset.pending='1';setTimeout(()=>{if(!group.isConnected)return;const item=document.createElement('div');item.id=name+'-svg';item.setAttribute('role','menuitem');item.textContent='Copy SVG';item.onclick=()=>navigator.clipboard.writeText('<svg xmlns="http://www.w3.org/2000/svg"><title>'+variant+'-'+name+'</title></svg>');group.append(item)},100)};
    group.onmouseleave=()=>group.querySelector('[role=menuitem]')?.remove();icons.append(group);
  }
}
// Hằng `tabs` cung cấp giá trị cấu hình hoặc dữ liệu dùng chung cho capability của module.
// Usage: đọc `tabs` tại nơi cần cùng một giá trị; không tạo bản sao cấu hình riêng nếu API đã cung cấp hằng này.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
const tabs=[...document.querySelectorAll('[role=tab]')];
function select(tab){tabs.forEach(t=>t.setAttribute('aria-selected',String(t===tab)));variant=tab.textContent.toLowerCase();render()}
tabs.forEach(tab=>tab.onclick=()=>{if(tab.getAttribute('aria-selected')==='true') throw Error('selected tab must not be clicked'); setTimeout(()=>select(tab),250)});select(tabs[0]);
</script></body></html>"#;

// Hàm `cli_copies_all_variants_and_preserves_unrelated_files` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cli_copies_all_variants_and_preserves_unrelated_files` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn cli_copies_all_variants_and_preserves_unrelated_files() {
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let addr = listener.local_addr().unwrap();
    listener.set_nonblocking(true).unwrap();
    let stop = Arc::new(AtomicBool::new(false));
    let server_stop = stop.clone();
    let server = thread::spawn(move || {
        while !server_stop.load(Ordering::Relaxed) {
            match listener.accept() {
                Ok((mut stream, _)) => {
                    let mut request = [0; 2048];
                    let _ = stream.read(&mut request);
                    let response = format!(
                        "HTTP/1.1 200 OK\r\nContent-Type: text/html\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{}",
                        PAGE.len(),
                        PAGE
                    );
                    let _ = stream.write_all(response.as_bytes());
                }
                Err(e) if e.kind() == std::io::ErrorKind::WouldBlock => {
                    thread::sleep(Duration::from_millis(5))
                }
                Err(e) => panic!("server: {e}"),
            }
        }
    });
    let dir: PathBuf = std::env::temp_dir().join(format!(
        "heroicons-e2e-{}-{}",
        std::process::id(),
        SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos()
    ));
    fs::create_dir_all(dir.join("solid")).unwrap();
    fs::write(dir.join("solid/alpha.svg"), "old").unwrap();
    fs::write(dir.join("solid/unrelated.txt"), "keep").unwrap();
    let output = Command::new(env!("CARGO_BIN_EXE_heroicons-cli"))
        .args([
            "--output",
            dir.to_str().unwrap(),
            "--url",
            &format!("http://{addr}/"),
        ])
        .output()
        .unwrap();
    stop.store(true, Ordering::Relaxed);
    server.join().unwrap();
    assert!(
        output.status.success(),
        "{}",
        String::from_utf8_lossy(&output.stderr)
    );
    for variant in ["outline", "solid", "mini", "micro"] {
        for name in ["alpha", "beta"] {
            assert_eq!(
                fs::read_to_string(dir.join(variant).join(format!("{name}.svg"))).unwrap(),
                format!(
                    "<svg xmlns=\"http://www.w3.org/2000/svg\"><title>{variant}-{name}</title></svg>"
                )
            );
        }
    }
    assert_eq!(
        fs::read_to_string(dir.join("solid/unrelated.txt")).unwrap(),
        "keep"
    );
    fs::remove_dir_all(dir).unwrap();
}

// Hàm `cli_rejects_unknown_arguments` thực hiện một bước xử lý cụ thể trong luồng của module và trả kết quả theo contract trên chữ ký.
// Usage: gọi `cli_rejects_unknown_arguments` từ module điều phối hoặc event handler; với hàm async, `await` kết quả trước khi cập nhật state.
// Liên kết: caller cung cấp input; hàm/kiểu này chuyển dữ liệu sang bước kế tiếp hoặc trả kết quả về caller.
#[test]
fn cli_rejects_unknown_arguments() {
    let output = Command::new(env!("CARGO_BIN_EXE_heroicons-cli"))
        .arg("--unknown")
        .output()
        .unwrap();
    assert!(!output.status.success());
    assert!(String::from_utf8_lossy(&output.stderr).contains("Unknown argument"));
}
