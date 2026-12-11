import hashlib
from io import BytesIO
from types import SimpleNamespace

import pytest
import streamlit as st
from PIL import Image
from streamlit.testing.v1 import AppTest


@pytest.fixture(autouse=True)
def app_arguments(monkeypatch):
    monkeypatch.setattr("sys.argv", ["app.py"])


def test_app_starts_without_loading_model():
    app = AppTest.from_file("../app.py").run()
    assert not app.exception
    assert app.title[0].value == "OCR Hoá Đơn Tiếng Việt"
    assert len(app.get("file_uploader")) == 1


def test_edit_and_preview_survive_reruns(monkeypatch):
    image_bytes = BytesIO()
    Image.new("RGB", (4, 3)).save(image_bytes, format="PNG")
    data = image_bytes.getvalue()
    upload = type("Upload", (), {"getvalue": lambda self: data, "name": "hoa_don.png"})()
    monkeypatch.setattr(st, "file_uploader", lambda *args, **kwargs: [upload])
    value = {"text": "| STT | Họ tên | Tiền mặt |\n| --- | --- | --- |\n| 1 | Nguyễn Văn An | 20.000 đ |"}
    monkeypatch.setattr(st.components.v2, "component", lambda *a, **kw: lambda **kwargs: SimpleNamespace(**value))
    app = AppTest.from_file("../app.py")
    app.session_state["selection"] = [("hoa_don.png", hashlib.sha256(data).hexdigest())]
    app.session_state["results"] = {0: {"text": "# Hóa đơn\nTổng: 10.000 đ", "error": None}}
    app.session_state["revision"] = 1
    app.run()
    assert not app.exception
    assert app.session_state["results"][0]["text"] == value["text"]
    assert any("20.000 đ" in item.value for item in app.markdown)
    assert len(app.get("download_button")) == 1
    assert app.text_input[0].value == "ket_qua_ocr.xlsx"
    app.text_input[1].set_value("Hóa đơn").run()
    assert not app.exception
    assert app.text_input[1].value == "Hóa đơn"
    app.run()
    assert app.session_state["results"][0]["text"] == value["text"]


def test_combined_excel_uses_each_edited_table(monkeypatch):
    from openpyxl import load_workbook

    image_bytes = BytesIO()
    Image.new("RGB", (2, 2)).save(image_bytes, format="PNG")
    data = image_bytes.getvalue()
    uploads = [type("Upload", (), {"getvalue": lambda self: data, "name": name})() for name in ("a.png", "b.png")]
    monkeypatch.setattr(st, "file_uploader", lambda *args, **kwargs: uploads)
    first = "| Tên |\n| --- |\n| Một |\n\n| Mã |\n| --- |\n| 001 |"
    second = "| Giá |\n| --- |\n| 181.000 |"
    monkeypatch.setattr(
        st.components.v2, "component",
        lambda *args, **kwargs: lambda **options: SimpleNamespace(text=options["data"]["text"]),
    )
    captured = {}
    from v_orc import excel

    original = excel.excel_file

    def capture(tables, names):
        captured["bytes"] = original(tables, names)
        return captured["bytes"]

    monkeypatch.setattr(excel, "excel_file", capture)
    app = AppTest.from_file("../app.py")
    digest = hashlib.sha256(data).hexdigest()
    app.session_state["selection"] = [("a.png", digest), ("b.png", digest)]
    app.session_state["results"] = {0: {"text": first, "error": None}, 1: {"text": second, "error": None}}
    app.session_state["revision"] = 1
    app.run()
    assert not app.exception
    assert len(app.get("download_button")) == 1
    book = load_workbook(BytesIO(captured["bytes"]))
    assert book.sheetnames == ["Anh 1 Bang 1", "Anh 1 Bang 2", "Anh 2 Bang 1"]
    assert [sheet["A2"].value for sheet in book] == ["Một", "001", "181.000"]


def test_changing_image_clears_previous_result(monkeypatch):
    image_bytes = BytesIO()
    Image.new("RGB", (4, 3)).save(image_bytes, format="PNG")
    data = image_bytes.getvalue()
    upload = type("Upload", (), {"getvalue": lambda self: data, "name": "hoa_don.png"})()
    monkeypatch.setattr(st, "file_uploader", lambda *args, **kwargs: [upload])
    app = AppTest.from_file("../app.py")
    app.session_state["selection"] = [("old-image", "hash")]
    app.session_state["results"] = {0: {"text": "Kết quả cũ", "error": None}}
    app.run()
    assert not app.exception
    assert len(app.text_area) == 0


def test_orientation_is_applied():
    from v_orc.ocr import read_image

    image = Image.new("RGB", (4, 3))
    exif = Image.Exif()
    exif[274] = 6
    data = BytesIO()
    image.save(data, format="JPEG", exif=exif)
    assert read_image(data.getvalue()).size == (3, 4)
