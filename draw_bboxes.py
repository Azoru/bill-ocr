#!/usr/bin/env python3
"""Draw DeepInfra OCR bounding boxes over an image.

Usage:
    python3 draw_bboxes.py IMAGE JSON [--output annotated.png] [--show-values]

JSON may be either the structured OCR document or a report whose ``text``
field contains that document as a JSON string.
"""

from __future__ import annotations

import argparse
import json
from pathlib import Path
from typing import Any

import matplotlib.pyplot as plt
from matplotlib.patches import Rectangle


COLORS = {
    "metadata": "#e41a1c",
    "column": "#377eb8",
    "cell": "#4daf4a",
    "footer": "#984ea3",
    "table": "#ff7f00",
    "row": "#a65628",
}


def parse_args() -> argparse.Namespace:
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("image", type=Path, help="source image")
    parser.add_argument("json_file", type=Path, help="OCR JSON or DeepInfra report JSON")
    parser.add_argument("--output", type=Path, help="save annotated image instead of only displaying it")
    parser.add_argument("--show-values", action="store_true", help="draw OCR values next to their boxes")
    parser.add_argument("--no-table-boxes", action="store_true", help="hide table and row bounding boxes")
    return parser.parse_args()


def load_document(path: Path) -> dict[str, Any]:
    payload = json.loads(path.read_text(encoding="utf-8"))
    if isinstance(payload, dict) and isinstance(payload.get("text"), str):
        payload = json.loads(payload["text"])
    if not isinstance(payload, dict):
        raise ValueError("OCR JSON must contain an object")
    return payload


def bbox(value: Any) -> tuple[float, float, float, float] | None:
    if not isinstance(value, list) or len(value) != 4:
        return None
    try:
        x_min, y_min, x_max, y_max = (float(item) for item in value)
    except (TypeError, ValueError):
        return None
    if x_max < x_min or y_max < y_min:
        return None
    return x_min, y_min, x_max, y_max


def image_dimensions(image: Any) -> tuple[int, int]:
    if len(image.shape) < 2:
        raise ValueError("image must have width and height")
    return int(image.shape[1]), int(image.shape[0])


def page_scales(document: dict[str, Any], image: Any) -> dict[int, tuple[float, float]]:
    image_width, image_height = image_dimensions(image)
    pages = document.get("pages", [])
    if not isinstance(pages, list) or not pages:
        raise ValueError("OCR JSON must contain a non-empty pages array")

    scales: dict[int, tuple[float, float]] = {}
    for position, page in enumerate(pages):
        if not isinstance(page, dict):
            raise ValueError(f"pages[{position}] must be an object")
        page_index = int(page.get("page_index", position))
        page_width = float(page.get("width", 0))
        page_height = float(page.get("height", 0))
        if page_width <= 0 or page_height <= 0:
            raise ValueError(f"pages[{position}] must have positive width and height")
        scales[page_index] = (image_width / page_width, image_height / page_height)
    return scales


def scale_bbox(
    coordinates: tuple[float, float, float, float] | None,
    scale: tuple[float, float],
) -> tuple[float, float, float, float] | None:
    if coordinates is None:
        return None
    scale_x, scale_y = scale
    x_min, y_min, x_max, y_max = coordinates
    return x_min * scale_x, y_min * scale_y, x_max * scale_x, y_max * scale_y


def page_scale(scales: dict[int, tuple[float, float]], page_index: Any) -> tuple[float, float]:
    try:
        index = int(page_index)
    except (TypeError, ValueError):
        index = 0
    if index not in scales:
        raise ValueError(f"page_index {index} is missing from pages")
    return scales[index]


def wrapper_bbox(
    wrapper: Any, scale: tuple[float, float]
) -> tuple[float, float, float, float] | None:
    return scale_bbox(bbox(wrapper.get("bbox")), scale) if isinstance(wrapper, dict) else None


def wrapper_value(wrapper: Any) -> str | None:
    if not isinstance(wrapper, dict):
        return None
    value = wrapper.get("value")
    return str(value) if value is not None else None


def add_box(
    axis: Any,
    coordinates: tuple[float, float, float, float] | None,
    color: str,
    label: str,
    value: str | None,
    show_values: bool,
    linewidth: float = 1.5,
    linestyle: str = "-",
) -> None:
    if coordinates is None:
        return
    x_min, y_min, x_max, y_max = coordinates
    axis.add_patch(
        Rectangle(
            (x_min, y_min),
            x_max - x_min,
            y_max - y_min,
            fill=False,
            edgecolor=color,
            linewidth=linewidth,
            linestyle=linestyle,
        )
    )
    if show_values and value:
        axis.text(
            x_min,
            max(0, y_min - 2),
            f"{label}: {value}",
            color=color,
            fontsize=7,
            ha="left",
            va="bottom",
            bbox={"facecolor": "white", "alpha": 0.75, "pad": 1, "edgecolor": "none"},
        )


def draw_metadata(
    axis: Any,
    document: dict[str, Any],
    show_values: bool,
    scale: tuple[float, float],
) -> None:
    metadata = document.get("document_metadata", {})
    if not isinstance(metadata, dict):
        return
    for field in ("title", "issued_date", "issuer_name", "national_header", "national_motto"):
        wrapper = metadata.get(field)
        add_box(
            axis,
            wrapper_bbox(wrapper, scale),
            COLORS["metadata"],
            field,
            wrapper_value(wrapper),
            show_values,
        )


def draw_tables(
    axis: Any,
    document: dict[str, Any],
    show_values: bool,
    hide_table_boxes: bool,
    scales: dict[int, tuple[float, float]],
) -> None:
    tables = document.get("tables", [])
    if not isinstance(tables, list):
        return
    for table_index, table in enumerate(tables):
        if not isinstance(table, dict):
            continue
        scale = page_scale(scales, table.get("page_index", 0))
        if not hide_table_boxes:
            add_box(axis, scale_bbox(bbox(table.get("bbox")), scale), COLORS["table"], f"table {table_index}", None, show_values, 2.0)
        for column_index, column in enumerate(table.get("columns", [])):
            if not isinstance(column, dict):
                continue
            add_box(axis, scale_bbox(bbox(column.get("bbox")), scale), COLORS["column"], f"column {column_index}", wrapper_value(column.get("name")), show_values)
        for row in table.get("rows", []):
            if not isinstance(row, dict):
                continue
            row_scale = page_scale(scales, row.get("page_index", table.get("page_index", 0)))
            if not hide_table_boxes:
                add_box(axis, scale_bbox(bbox(row.get("bbox")), row_scale), COLORS["row"], f"row {row.get('row_index', '?')}", None, show_values, 0.8, "--")
            for cell in row.get("cells", []):
                if not isinstance(cell, dict):
                    continue
                value = cell.get("value")
                add_box(axis, scale_bbox(bbox(cell.get("bbox")), row_scale), COLORS["cell"], f"cell {cell.get('column_index', '?')}", wrapper_value(value), show_values)
                add_box(axis, wrapper_bbox(value, row_scale), COLORS["metadata"], "text", wrapper_value(value), show_values, 0.8, ":")


def draw_footer(
    axis: Any,
    document: dict[str, Any],
    show_values: bool,
    scales: dict[int, tuple[float, float]],
) -> None:
    footer = document.get("footer", {})
    if not isinstance(footer, dict):
        return
    for collection in ("key_value_pairs", "signature_regions", "text_regions"):
        regions = footer.get(collection, [])
        if not isinstance(regions, list):
            continue
        for index, region in enumerate(regions):
            if not isinstance(region, dict):
                continue
            value = region.get("text") or region.get("value")
            if collection == "key_value_pairs":
                key = wrapper_value(region.get("key")) or ""
                value = f"{key}: {wrapper_value(region.get('value')) or ''}"
            else:
                value = wrapper_value(value)
            scale = page_scale(scales, region.get("page_index", 0))
            add_box(axis, scale_bbox(bbox(region.get("bbox")), scale), COLORS["footer"], f"{collection} {index}", value, show_values)


def main() -> None:
    args = parse_args()
    image = plt.imread(args.image)
    document = load_document(args.json_file)
    scales = page_scales(document, image)
    default_scale = page_scale(scales, 0)

    figure, axis = plt.subplots(figsize=(12, 12))
    axis.imshow(image)
    draw_metadata(axis, document, args.show_values, default_scale)
    draw_tables(axis, document, args.show_values, args.no_table_boxes, scales)
    draw_footer(axis, document, args.show_values, scales)
    axis.set_axis_off()
    axis.set_title(args.image.name)
    figure.tight_layout()

    if args.output:
        figure.savefig(args.output, dpi=200, bbox_inches="tight")
        print(f"Saved {args.output}")
    else:
        plt.show()


if __name__ == "__main__":
    main()
