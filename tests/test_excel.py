from io import BytesIO

import pytest
from openpyxl import load_workbook

from v_orc.excel import excel_file, markdown_tables


def test_tables_follow_gfm_and_render_inline_text():
    markdown = """Tiêu đề

| Tên | Giá | Ghi chú |
| --- | --- | --- |
| **An** | 181.000 | A\\|B |
| ~~Bình~~ | [xem](https://example.org) |
| C | 0 | đủ | thừa |

```text
| Không | phải bảng |
| --- | --- |
```

| Mã |
| --- |
| `001` |
"""
    assert markdown_tables(markdown) == [
        [["Tên", "Giá", "Ghi chú"], ["An", "181.000", "A|B"], ["Bình", "xem", ""], ["C", "0", "đủ"]],
        [["Mã"], ["001"]],
    ]


def test_export_preserves_text_and_prevents_formulas():
    tables = [[['Tên', 'Giá', 'Mã'], ['An', '181.000', '=1+1'], ['', '001', '']]]
    workbook = load_workbook(BytesIO(excel_file(tables, ["Bảng một"])))
    assert workbook.sheetnames == ["Bảng một"]
    sheet = workbook.active
    assert sheet['B2'].value == '181.000'
    assert sheet['C2'].value == '=1+1'
    assert sheet['C2'].data_type == 's'
    assert sheet['B3'].value == '001'
    assert sheet['A3'].value in (None, '')


def test_multiple_sheets():
    workbook = load_workbook(BytesIO(excel_file([[["A"]], [["B"]]], ["Thứ nhất", "Thứ hai"])))
    assert workbook.sheetnames == ["Thứ nhất", "Thứ hai"]
    assert workbook["Thứ hai"]["A1"].value == "B"


@pytest.mark.parametrize("names", [[""], ["A/B"], ["a" * 32], ["'a"], ["a'"], ["Tên", "tên"]])
def test_invalid_sheet_names(names):
    with pytest.raises(ValueError):
        excel_file([[["A"]]] * len(names), names)


def test_no_tables():
    assert markdown_tables("Không có bảng") == []
    with pytest.raises(ValueError):
        excel_file([], [])
