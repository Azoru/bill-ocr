"""Streamlit interface for the cloud invoice OCR experiment."""

import hashlib

import streamlit as st
from loguru import logger
from rich.console import Console
from rich.traceback import install

from v_orc.cli import parse_args
from v_orc.excel import excel_file, markdown_tables
from v_orc.ocr import ConfigurationError, InvalidImageError, load_config, read_image
from v_orc.runner import get_runner

install(show_locals=False, max_frames=0)
console = Console(stderr=True)
settings = parse_args()

markdown_editor = st.components.v2.component(
    "markdown_editor",
    html='<label for="editor">Chỉnh sửa kết quả Markdown</label><textarea id="editor"></textarea>',
    css="""
        label { display: block; margin-bottom: 0.5rem; color: var(--st-text-color); }
        textarea { box-sizing: border-box; width: 100%; height: 400px; resize: vertical;
            padding: 0.75rem; border: 1px solid var(--st-border-color, #aaa);
            border-radius: 0.5rem; color: var(--st-text-color);
            background: var(--st-secondary-background-color); font: inherit; }
    """,
    js="""
        export default function({parentElement, data, setStateValue}) {
            const editor = parentElement.querySelector('textarea');
            if (editor.value !== data.text && document.activeElement !== editor
                && parentElement.activeElement !== editor) editor.value = data.text;
            editor.oninput = () => setStateValue('text', editor.value);
        }
    """,
)

st.set_page_config(page_title="OCR hóa đơn", page_icon="📄", layout="wide")
st.markdown(
    """<style>
    .stMainBlockContainer { width: 90vw; max-width: 90vw; padding-left: 0; padding-right: 0; }
    </style>""",
    unsafe_allow_html=True,
)
st.title("OCR Hoá Đơn Tiếng Việt")
st.caption("Kết quả chỉ mang tính thử nghiệm; cần đối chiếu với hóa đơn gốc, đặc biệt với chữ viết tay.")
st.warning("Khi nhấn Nhận dạng, ảnh sẽ được gửi tới nhà cung cấp API đã cấu hình. Chỉ sử dụng dữ liệu được phép gửi ra ngoài.")

uploads = st.file_uploader("Chọn ảnh hóa đơn", type=["png", "jpg", "jpeg", "webp"], accept_multiple_files=True)
files = [(item.name, item.getvalue()) for item in uploads]
selection = [(name, hashlib.sha256(data).hexdigest()) for name, data in files]
if st.session_state.get("selection") != selection:
    st.session_state.selection = selection
    st.session_state.pop("results", None)

if files and st.button("Nhận dạng", type="primary"):
    images = []
    errors = {}
    for index, (_, data) in enumerate(files):
        try:
            images.append((index, read_image(data)))
        except InvalidImageError as exc:
            errors[index] = str(exc)
    if images:
        try:
            config = load_config()
            runner = get_runner(settings.concurrency, settings.max_rpm, settings.ratio)
            with st.spinner("Đang nhận dạng các ảnh…"):
                responses = runner.submit(images, config)
            errors.update({index: message for index, (text, message) in responses.items() if message})
            texts = {index: text for index, (text, message) in responses.items() if not message}
        except ConfigurationError as exc:
            st.error(str(exc))
            texts = {}
        except Exception:  # noqa: BLE001
            logger.error("Nhận dạng thất bại; kiểm tra traceback trong terminal")
            console.print_exception(show_locals=False, max_frames=0)
            st.error("Không thể nhận dạng. Kiểm tra traceback trong terminal.")
            texts = {}
    else:
        texts = {}
    st.session_state.results = {index: {"text": texts.get(index), "error": errors.get(index)} for index in range(len(files))}
    st.session_state.revision = st.session_state.get("revision", 0) + 1

for index, (name, data) in enumerate(files):
    st.divider()
    st.subheader(f"Ảnh {index + 1}: {name}")
    if "results" not in st.session_state:
        continue
    result = st.session_state.results[index]
    if result["error"]:
        st.error(result["error"])
        continue
    if result["text"] is None:
        continue
    editor, preview = st.columns(2)
    with editor:
        edited = markdown_editor(
            key=f"editor_{index}_{st.session_state.revision}",
            data={"text": result["text"]}, default={"text": result["text"]}, on_text_change=lambda: None,
        )
        if edited.text is not None:
            result["text"] = edited.text
    with preview:
        st.subheader("Xem trước")
        st.markdown(result["text"])
    st.image(data, caption="Ảnh đầu vào", width=300)

if "results" in st.session_state:
    st.subheader("Xuất Excel")
    all_tables = []
    for index, (name, _) in enumerate(files):
        result = st.session_state.results[index]
        if result["error"] or result["text"] is None:
            continue
        for table_index, table in enumerate(markdown_tables(result["text"])):
            all_tables.append((index, name, table_index, table))

    if not all_tables:
        st.info("Không có bảng Markdown hợp lệ để xuất.")
    else:
        filename = st.text_input("Tên file Excel", value="ket_qua_ocr.xlsx", key="excel_filename")
        names = [
            st.text_input(
                f"Tên sheet cho ảnh {index + 1} ({name}), bảng {table_index + 1}",
                value=f"Anh {index + 1} Bang {table_index + 1}", key=f"sheet_{index}_{table_index}",
            )
            for index, name, table_index, _ in all_tables
        ]
        try:
            if not filename.strip() or not filename.lower().endswith(".xlsx") or any(c in filename for c in "/\\"):
                raise ValueError("Tên file phải kết thúc bằng .xlsx và không chứa dấu / hoặc \\")
            content = excel_file([table for _, _, _, table in all_tables], names)
        except ValueError as exc:
            st.error(str(exc))
        else:
            st.download_button(
                "Tải file Excel", content, file_name=filename,
                mime="application/vnd.openxmlformats-officedocument.spreadsheetml.sheet", key="download_excel",
            )
