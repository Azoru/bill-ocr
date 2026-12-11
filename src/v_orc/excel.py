"""Export rendered Markdown tables as text-only Excel worksheets."""

import re
from io import BytesIO

from markdown_it import MarkdownIt
from openpyxl import Workbook


def markdown_tables(text: str) -> list[list[list[str]]]:
    parser = MarkdownIt("commonmark").enable(["table", "strikethrough"])
    tables = []
    table = None
    row = None
    for token in parser.parse(text):
        if token.type == "table_open":
            table = []
        elif token.type == "tr_open":
            row = []
        elif token.type == "inline" and row is not None:
            row.append("".join(
                child.content if child.type in {"text", "code_inline", "html_inline"}
                else "\n" if child.type in {"softbreak", "hardbreak"} else ""
                for child in token.children or []
            ))
        elif token.type == "tr_close":
            table.append(row)
            row = None
        elif token.type == "table_close":
            tables.append(table)
            table = None
    return tables


def excel_file(tables: list[list[list[str]]], names: list[str]) -> bytes:
    if not tables or len(tables) != len(names):
        raise ValueError("Cần một tên sheet cho mỗi bảng.")
    if any(not name.strip() or len(name) > 31 or re.search(r"[\\/*?:\[\]]", name)
           or name.startswith("'") or name.endswith("'") for name in names):
        raise ValueError("Tên sheet không hợp lệ: tối đa 31 ký tự, không chứa \\ / * ? : [ ] hoặc dấu nháy ở đầu/cuối.")
    if len({name.casefold() for name in names}) != len(names):
        raise ValueError("Tên các sheet không được trùng nhau.")
    workbook = Workbook()
    workbook.remove(workbook.active)
    for table, name in zip(tables, names, strict=True):
        sheet = workbook.create_sheet(name)
        for values in table:
            sheet.append(values)
            for cell in sheet[sheet.max_row]:
                cell.data_type = "s"
    output = BytesIO()
    workbook.save(output)
    return output.getvalue()
