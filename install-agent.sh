#!/usr/bin/env bash
# Cài trong dự án, không thay đổi các skill chung trên máy.
set -euo pipefail
cd "$(dirname "$0")"
root="$PWD"
studio="$root/bin/content-studio-skill"
revision=866e597043cc65b1e4ba538783b3b8ce54ae1ade
export PYTHONUTF8=1

fail() { echo "Chưa cài xong: $*" >&2; exit 1; }
for tool in git ffmpeg ffprobe; do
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

echo "[3/4] Cài môi trường riêng cho nghiên cứu, bài viết và video"
# Có thể đã có python nhưng chưa có pip nếu lần trước thiếu python3-venv.
"$python" -m venv .venv || fail "không tạo được venv. Trên Ubuntu kiểm tra gói python3-venv."
venv_python=.venv/bin/python
if [[ -f .venv/Scripts/python.exe ]]; then
  venv_python=.venv/Scripts/python.exe
fi
"$venv_python" -m pip install -q -r requirements.txt 'youtube-transcript-api>=1.2,<2'
"$venv_python" -m playwright install chromium

echo "[4/4] Kiểm tra Chromium và đường đọc nguồn (không gọi AI hay đăng bài)"
"$venv_python" - <<'PY'
import cv2, edge_tts, numpy, PIL, requests, yaml, youtube_transcript_api, yt_dlp
from playwright.sync_api import sync_playwright

with sync_playwright() as playwright:
    playwright.chromium.launch().close()
PY
"$venv_python" skills/social-writer/scripts/read_secondbrain.py \
  --secondbrain "$root" --limit 1 >/dev/null
echo "OK: SecondBrain + 4 skill Content tại $studio. Chưa bật Telegram hoặc đăng bài."
