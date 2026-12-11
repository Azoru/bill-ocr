"""Check the configured OpenAI-compatible endpoint without sending invoice data."""

from loguru import logger
from openai import OpenAI
from rich.console import Console
from rich.traceback import install

from v_orc.ocr import ConfigurationError, load_config

install(show_locals=False, max_frames=0)
console = Console(stderr=True)


def main() -> int:
    try:
        config = load_config()
    except ConfigurationError:
        logger.error("Không thể kiểm tra endpoint vì thiếu cấu hình API")
        console.print_exception(show_locals=False, max_frames=0)
        return 1

    logger.info("Đang kiểm tra endpoint và metadata model")
    try:
        with OpenAI(api_key=config.api_key, base_url=config.base_url, timeout=15, max_retries=0) as client:
            client.models.retrieve(config.model)
    except Exception:  # noqa: BLE001 - report diagnostics for any API failure
        logger.error("Kiểm tra endpoint thất bại")
        console.print_exception(show_locals=False, max_frames=0)
        return 1
    logger.success("Endpoint đã trả về metadata model; chưa kiểm tra khả năng xử lý ảnh")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
