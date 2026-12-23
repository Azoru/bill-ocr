#!/usr/bin/env python3
"""Export a structured DeepInfra OCR document to an Excel workbook.

Usage:
    python export_excel.py OCR_JSON --output document.xlsx

The input may be the structured OCR document itself or a report object whose
``text`` field contains the structured document as a JSON string.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

from openpyxl import Workbook
from openpyxl.styles import Alignment, Font
from openpyxl.utils import get_column_letter


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("json_file", type=Path, help="structured OCR JSON or OCR report JSON")
    parser.add_argument("--output", type=Path, required=True, help="output .xlsx path")
    return parser.parse_args()


def load_document(path: Path) -> dict[str, Any]:
    payload = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(payload, dict) and isinstance(payload.get("text"), str):
        payload = json.loads(payload["text"])
    if not isinstance(payload, dict):
        raise ValueError("OCR JSON must contain an object")
    return payload


def wrapper_value(value: Any) -> Any:
    if value is None:
        return None
    if isinstance(value, dict) and "value" in value:
        return value["value"]
    return value


def sheet_title(table: dict[str, Any], position: int) -> str:
    index = table.get("table_index", position)
    return f"Table {index + 1}"[:31]


def write_cell(sheet: Any, row: int, column: int, value: Any) -> None:
    sheet.cell(row=row, column=column, value=wrapper_value(value))


def export_table(workbook: Workbook, table: dict[str, Any], position: int) -> None:
    sheet = workbook.create_sheet(sheet_title(table, position))
    columns = table.get("columns", [])
    if not isinstance(columns, list):
        raise ValueError(f"tables[{position}].columns must be an array")

    for column in columns:
        if not isinstance(column, dict):
            continue
        column_index = column.get("column_index")
        if not isinstance(column_index, int) or column_index < 0:
            raise ValueError(f"tables[{position}] contains an invalid column_index")
        write_cell(sheet, 1, column_index + 1, column.get("name"))

    header_count = len(columns)
    for column in range(1, header_count + 1):
        cell = sheet.cell(row=1, column=column)
        cell.font = Font(bold=True)
        cell.alignment = Alignment(horizontal="center", vertical="center")

    row_count = table.get("row_count", 0)
    if not isinstance(row_count, int) or row_count < 0:
        raise ValueError(f"tables[{position}].row_count must be a non-negative integer")

    rows = table.get("rows", [])
    if not isinstance(rows, list):
        raise ValueError(f"tables[{position}].rows must be an array")

    for row in rows:
        if not isinstance(row, dict):
            continue
        row_index = row.get("row_index")
        if not isinstance(row_index, int) or row_index < 0:
            raise ValueError(f"tables[{position}] contains an invalid row_index")
        excel_row = row_index + 2
        cells = row.get("cells", [])
        if not isinstance(cells, list):
            raise ValueError(f"tables[{position}].rows[{row_index}].cells must be an array")

        for cell in cells:
            if not isinstance(cell, dict):
                continue
            column_index = cell.get("column_index")
            row_span = cell.get("row_span", 1)
            col_span = cell.get("col_span", 1)
            if not isinstance(column_index, int) or column_index < 0:
                raise ValueError(f"tables[{position}] contains an invalid cell column_index")
            if not isinstance(row_span, int) or row_span < 1:
                raise ValueError(f"tables[{position}] contains an invalid row_span")
            if not isinstance(col_span, int) or col_span < 1:
                raise ValueError(f"tables[{position}] contains an invalid col_span")

            excel_column = column_index + 1
            write_cell(sheet, excel_row, excel_column, cell.get("value"))
            if row_span > 1 or col_span > 1:
                sheet.merge_cells(
                    start_row=excel_row,
                    start_column=excel_column,
                    end_row=excel_row + row_span - 1,
                    end_column=excel_column + col_span - 1,
                )

    sheet.freeze_panes = "A2"
    sheet.auto_filter.ref = f"A1:{get_column_letter(max(header_count, 1))}{max(row_count + 1, 2)}"
    sheet.column_dimensions["A"].width = 12
    for column in range(2, max(header_count, 1) + 1):
        sheet.column_dimensions[get_column_letter(column)].width = 24


def export_document(document: dict[str, Any], output: Path) -> None:
    tables = document.get("tables", [])
    if not isinstance(tables, list):
        raise ValueError("OCR JSON tables must be an array")

    workbook = Workbook()
    default_sheet = workbook.active
    workbook.remove(default_sheet)
    for position, table in enumerate(tables):
        if not isinstance(table, dict):
            raise ValueError(f"tables[{position}] must be an object")
        export_table(workbook, table, position)
    if not tables:
        workbook.create_sheet("Document")
    output.parent.mkdir(parents=True, exist_ok=True)
    workbook.save(output)


def main() -> None:
    args = parse_args()
    export_document(load_document(args.json_file), args.output)
    print(f"Saved {args.output}")


if __name__ == "__main__":
    main()
