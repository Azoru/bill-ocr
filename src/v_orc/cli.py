"""Command-line options for the Streamlit application."""

import argparse
import math


def parse_args(args=None):
    parser = argparse.ArgumentParser(description="Thử nghiệm OCR nhiều ảnh")
    parser.add_argument("--concurrency", type=int, default=3, help="Số request tối đa đang chạy")
    parser.add_argument("--max-rpm", type=int, default=60, help="Giới hạn request mỗi phút")
    parser.add_argument("--ratio", type=float, default=0.8, help="Tỷ lệ áp dụng cho max-rpm")
    result = parser.parse_args(args)
    if result.concurrency < 1 or result.max_rpm < 1 or not math.isfinite(result.ratio) or not 0 < result.ratio <= 1:
        parser.error("concurrency và max-rpm phải dương; ratio phải trong khoảng (0, 1]")
    if math.floor(result.max_rpm * result.ratio) < 1:
        parser.error("floor(max-rpm * ratio) phải ít nhất bằng 1")
    return result
