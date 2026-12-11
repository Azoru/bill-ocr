FROM ghcr.io/astral-sh/uv:0.12.23 AS uv

FROM python:3.12.14-slim

COPY --from=uv /uv /uvx /usr/local/bin/
WORKDIR /app
ENV UV_LINK_MODE=copy \
    UV_PYTHON_DOWNLOADS=never \
    PYTHONUNBUFFERED=1

COPY pyproject.toml uv.lock README.md ./
COPY src ./src
COPY app.py ./
COPY tools ./tools
RUN uv sync --locked --no-dev --no-python-downloads

EXPOSE 8501
ENTRYPOINT ["/app/.venv/bin/streamlit", "run", "/app/app.py", "--server.address=0.0.0.0", "--server.port=8501", "--server.headless=true"]
