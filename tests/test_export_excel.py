from __future__ import annotations

import json
from pathlib import Path

import openpyxl
import pytest

from export_excel import export_document, load_document


def structured_document() -> dict:
    return {
        "document_metadata": {
            "title": {"value": "BẢNG THEO DÕI"},
        },
        "pages": [{"page_index": 0, "width": 800, "height": 1000}],
        "tables": [
            {
                "table_index": 0,
                "page_index": 0,
                "columns": [
                    {"column_index": 0, "name": {"value": "STT"}},
                    {"column_index": 1, "name": {"value": "Tên"}},
                    {"column_index": 2, "name": {"value": "Số tiền"}},
                ],
                "row_count": 3,
                "rows": [
                    {
                        "row_index": 0,
                        "cells": [
                            {"column_index": 0, "row_span": 1, "col_span": 1, "value": {"value": "1"}},
                            {"column_index": 1, "row_span": 1, "col_span": 1, "value": {"value": "Bút"}},
                            {"column_index": 2, "row_span": 1, "col_span": 1, "value": None},
                        ],
                    },
                    {
                        "row_index": 2,
                        "cells": [
                            {"column_index": 0, "row_span": 1, "col_span": 1, "value": {"value": "Tổng"}},
                            {"column_index": 1, "row_span": 1, "col_span": 2, "value": {"value": "181.000"}},
                        ],
                    },
                ],
            }
        ],
        "footer": {"key_value_pairs": [], "signature_regions": [], "text_regions": []},
    }


def test_export_writes_headers_values_nulls_and_sparse_rows(tmp_path: Path) -> None:
    output = tmp_path / "document.xlsx"

    export_document(structured_document(), output)

    workbook = openpyxl.load_workbook(output)
    sheet = workbook["Table 1"]
    assert [sheet.cell(1, column).value for column in range(1, 4)] == ["STT", "Tên", "Số tiền"]
    assert [sheet.cell(2, column).value for column in range(1, 4)] == ["1", "Bút", None]
    assert [sheet.cell(3, column).value for column in range(1, 4)] == [None, None, None]
    assert [sheet.cell(4, column).value for column in range(1, 4)] == ["Tổng", "181.000", None]


def test_export_preserves_cell_merges(tmp_path: Path) -> None:
    output = tmp_path / "document.xlsx"

    export_document(structured_document(), output)

    workbook = openpyxl.load_workbook(output)
    assert "B4:C4" in {str(merged) for merged in workbook["Table 1"].merged_cells.ranges}


def test_load_document_accepts_report_text_and_rejects_non_object(tmp_path: Path) -> None:
    report = tmp_path / "report.json"
    report.write_text(json.dumps({"text": json.dumps(structured_document())}), encoding="utf-8")
    assert load_document(report)["tables"][0]["table_index"] == 0

    invalid = tmp_path / "invalid.json"
    invalid.write_text("[]", encoding="utf-8")
    with pytest.raises(ValueError, match="object"):
        load_document(invalid)
