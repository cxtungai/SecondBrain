#!/usr/bin/env bash
# Cài trong dự án, không thay đổi các skill chung trên máy.
set -euo pipefail
cd "$(dirname "$0")"
root="$PWD"
studio="$root/bin/content-studio-skill"
revision=866e597043cc65b1e4ba538783b3b8ce54ae1ade
export PYTHONUTF8=1

fail() { echo "Chưa cài xong: $*" >&2; exit 1; }
tools=(git)
case "$#:${1:-}" in
  0:) ;;
  1:--video) tools+=(ffmpeg ffprobe) ;;
  *) fail "cách dùng: bash install-agent.sh [--video]" ;;
esac
for tool in "${tools[@]}"; do
  command -v "$tool" >/dev/null || fail "thiếu $tool trong PATH."
done
case "$(uname -s)" in
  MINGW*|MSYS*|CYGWIN*) python=python ;;
  *) python=python3 ;;
esac
"$python" -c 'import sys, venv; sys.exit(sys.version_info < (3,10))' ||
  fail "cần Python 3.10+ có venv."

echo "[1/4] Kiểm tra SecondBrain"
bash sb check

echo "[2/4] Chuẩn bị Content Studio"
if [[ ! -e "$studio" ]]; then
  mkdir -p bin
  git clone --no-checkout https://github.com/cxtungai/content-studio-skill.git "$studio"
  git -C "$studio" checkout --detach "$revision"
fi
cd "$studio"
[[ -d .git && "$(git rev-parse HEAD)" == "$revision" ]] ||
  fail "khác phiên bản tại $studio. Giữ lại thư mục cũ ở nơi khác rồi chạy lại."
changes=$(git status --porcelain)
[[ -z "$changes" ]] || fail "có thay đổi cục bộ tại $studio, không ghi đè."
for skill in social-writer whiteboard-video chart-replay social-publisher; do
  [[ -s skills/$skill/SKILL.md ]] || fail "thiếu skill $skill."
done

echo "[3/4] Cài môi trường riêng cho SecondBrain"
# Có thể đã có python nhưng chưa có pip nếu lần trước thiếu python3-venv.
"$python" -m venv .venv || fail "không tạo được venv. Trên Ubuntu kiểm tra gói python3-venv."
venv_python=.venv/bin/python
if [[ -f .venv/Scripts/python.exe ]]; then
  venv_python=.venv/Scripts/python.exe
fi
packages=('youtube-transcript-api>=1.2,<2')
if [[ ${1:-} == --video ]]; then
  packages+=(-r requirements.txt 'playwright>=1.49')
else
  packages+=('PyYAML>=6.0.2,<7' 'yt-dlp>=2024.10.0' 'requests>=2.31.0')
fi
"$venv_python" -m pip install -q "${packages[@]}"

echo "[4/4] Kiểm tra môi trường và đường đọc nguồn (không gọi AI hay đăng bài)"
"$venv_python" -c 'import requests, yaml, youtube_transcript_api, yt_dlp'
"$venv_python" skills/social-writer/scripts/read_secondbrain.py \
  --secondbrain "$root" --limit 1 >/dev/null
if [[ ${1:-} == --video ]]; then
  "$venv_python" - <<'PY'
import shutil, subprocess, sys
import cv2, edge_tts, numpy, PIL
from playwright.sync_api import Error, sync_playwright

# Dùng cùng thứ tự với chart_replay.py. Không tải Chrome giao diện.
chrome = shutil.which("google-chrome") or shutil.which("chromium") or shutil.which("chromium-browser")
with sync_playwright() as playwright:
    if chrome:
        try:
            playwright.chromium.launch(executable_path=chrome, headless=True).close()
        except Error:
            print(f"Không mở được {chrome}. Khi chạy Chart Replay, cần loại Chrome lỗi khỏi PATH của lệnh đó.", file=sys.stderr)
        else:
            sys.exit(0)
    subprocess.run([sys.executable, "-m", "playwright", "install", "--only-shell", "chromium"], check=True)
    playwright.chromium.launch(headless=True).close()
PY
  echo "OK: Đã kiểm tra cả công cụ dựng video."
else
  echo "OK: Nghiên cứu và viết bài. Khi cần dựng video, chạy bash install-agent.sh --video."
fi
