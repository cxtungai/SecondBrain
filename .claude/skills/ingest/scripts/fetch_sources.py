#!/usr/bin/env python3
"""Multi-source ingest fetcher for SecondBrain (/ingest skill).

Separates:
  - Evergreen mode (default): all-time foundational YouTube + web/news sources.
  - Trending mode (when user specifies a time window like '3 ngày qua', 'tuần này',
    'hôm nay', '7d', or trending cues): strictly filters to the requested N days.
  - Long YouTube URL mode: extracts 100% full transcript and splits into chunks.
"""

from __future__ import annotations

import argparse
import datetime as dt
import email.utils
import json
import re
import shutil
import subprocess
import sys
import urllib.parse
import urllib.request
import xml.etree.ElementTree as ET
from typing import Any

YT_URL_RE = re.compile(
    r"(?:https?://)?(?:www\.|m\.)?(?:youtube\.com/(?:watch\?v=|shorts/|live/)|youtu\.be/)([A-Za-z0-9_-]{11})"
)

TIME_PATTERNS: list[tuple[re.Pattern[str], Any]] = [
    (re.compile(r"\b(\d+)\s*(?:ngày|ngay|day|days|d)\s+(?:vừa qua|vua qua|qua|gần nhất|gan nhat|trở lại|tro lai|ago)\b", re.I), lambda m: int(m.group(1))),
    (re.compile(r"\b(?:trong|last|past)\s+(\d+)\s*(?:ngày|ngay|day|days|d)(?:\s+(?:vừa qua|vua qua|qua|gần nhất|gan nhat))?\b", re.I), lambda m: int(m.group(1))),
    (re.compile(r"\b(\d+)\s*(?:giờ|gio|tiếng|tieng|hour|hours|h)\s+(?:vừa qua|vua qua|qua|gần nhất|gan nhat|ago)\b", re.I), lambda m: max(1, (int(m.group(1)) + 23) // 24)),
    (re.compile(r"\b(?:trong|last|past)\s+(\d+)\s*(?:giờ|gio|tiếng|tieng|hour|hours|h)\b", re.I), lambda m: max(1, (int(m.group(1)) + 23) // 24)),
    (re.compile(r"\b(\d+)\s*(?:tuần|tuan|week|weeks|w)\s+(?:vừa qua|vua qua|qua|gần nhất|gan nhat|ago)\b", re.I), lambda m: int(m.group(1)) * 7),
    (re.compile(r"\b(?:trong|last|past)\s+(\d+)\s*(?:tuần|tuan|week|weeks|w)\b", re.I), lambda m: int(m.group(1)) * 7),
    (re.compile(r"\b(\d+)\s*(?:tháng|thang|month|months)\s+(?:vừa qua|vua qua|qua|gần nhất|gan nhat|ago)\b", re.I), lambda m: int(m.group(1)) * 30),
    (re.compile(r"\b(?:trong|last|past)\s+(\d+)\s*(?:tháng|thang|month|months)\b", re.I), lambda m: int(m.group(1)) * 30),
    (re.compile(r"\b(hôm nay|hom nay|today|24h\s*qua)\b", re.I), lambda _: 1),
    (re.compile(r"\b(hôm qua|hom qua|yesterday)\b", re.I), lambda _: 2),
    (re.compile(r"\b(tuần này|tuan nay|tuần qua|tuan qua|this week|past week)\b", re.I), lambda _: 7),
    (re.compile(r"\b(tháng này|thang nay|tháng qua|thang qua|this month|past month)\b", re.I), lambda _: 30),
]

TRENDING_KEYWORDS_RE = re.compile(
    r"\b(trending|trend|tin nóng|tin nong|mới nhất|moi nhat|breaking|news|biến động|bien dong|cập nhật|cap nhat)\b",
    re.I,
)


def parse_query_intent(raw_query: str) -> dict[str, Any]:
    """Classify query into youtube_url | trending (with exact days) | evergreen."""
    q = (raw_query or "").strip()
    m_url = YT_URL_RE.search(q)
    if m_url:
        return {
            "mode": "youtube_url",
            "video_id": m_url.group(1),
            "url": f"https://www.youtube.com/watch?v={m_url.group(1)}",
            "clean_topic": q,
            "days": None,
            "time_window": "single-video",
        }

    detected_days: int | None = None
    clean = q
    for pat, resolver in TIME_PATTERNS:
        m = pat.search(clean)
        if m:
            detected_days = max(1, min(365, resolver(m)))
            clean = (clean[: m.start()] + " " + clean[m.end() :]).strip()
            break

    has_trending_kw = bool(TRENDING_KEYWORDS_RE.search(q))
    if detected_days is not None or has_trending_kw:
        days = detected_days if detected_days is not None else 7
        clean = TRENDING_KEYWORDS_RE.sub("", clean).strip()
        clean = re.sub(r"^(nghiên cứu|nghien cuu|tìm hiểu|tim hieu|chủ đề|chu de|về|ve)\s+", "", clean, flags=re.I).strip()
        clean = re.sub(r"\s{2,}", " ", clean) or q
        return {
            "mode": "trending",
            "clean_topic": clean,
            "days": days,
            "time_window": f"{days}d",
        }

    clean = re.sub(r"^(nghiên cứu|nghien cuu|tìm hiểu|tim hieu|chủ đề|chu de|về|ve)\s+", "", q, flags=re.I).strip()
    return {
        "mode": "evergreen",
        "clean_topic": clean or q,
        "days": None,
        "time_window": "all-time",
    }


def _fetch_transcript(video_id: str) -> tuple[str, str]:
    try:
        from youtube_transcript_api import YouTubeTranscriptApi
    except Exception:
        return "", ""

    try:
        api = YouTubeTranscriptApi()
        tlist = api.list(video_id)
        chosen = None
        for lang in ("vi", "en"):
            try:
                chosen = tlist.find_transcript([lang])
                break
            except Exception:
                continue
        if chosen is None:
            chosen = next(iter(tlist), None)
        if chosen is None:
            return "", ""
        entries = chosen.fetch()
        parts = [getattr(e, "text", None) or (e.get("text", "") if isinstance(e, dict) else "") for e in entries]
        text = re.sub(r"\s+", " ", " ".join(p.strip() for p in parts if p)).strip()
        return text, getattr(chosen, "language_code", "unknown")
    except Exception:
        return "", ""


def _parse_relative_age_days(text: str) -> int | None:
    s = (text or "").lower()
    if any(k in s for k in ("second", "minute", "hour", "giây", "phút", "giờ", "hôm nay")):
        return 0
    m = re.search(r"(\d+)\s*(day|ngày)", s)
    if m:
        return int(m.group(1))
    m = re.search(r"(\d+)\s*(week|tuần)", s)
    if m:
        return int(m.group(1)) * 7
    m = re.search(r"(\d+)\s*(month|tháng)", s)
    if m:
        return int(m.group(1)) * 30
    m = re.search(r"(\d+)\s*(year|năm)", s)
    if m:
        return int(m.group(1)) * 365
    return None


def _search_youtube(topic: str, mode: str, days: int | None, limit: int = 5) -> list[dict[str, Any]]:
    ytdlp = shutil.which("yt-dlp")
    if not ytdlp:
        return []

    encoded = urllib.parse.quote_plus(topic)
    if mode == "trending":
        # sp=EgIIAg (today), EgIIAw (this week), EgIIBA (this month)
        if days is not None and days <= 1:
            sp = "EgIIAg%253D%253D"
        elif days is not None and days <= 7:
            sp = "CAMSBAgDEAE%253D"
        else:
            sp = "CAMSBAgEEAE%253D"
        query_url = f"https://www.youtube.com/results?search_query={encoded}&sp={sp}"
    else:
        query_url = f"https://www.youtube.com/results?search_query={encoded}&sp=EgIQAQ%253D%253D"

    cmd = [ytdlp, "--flat-playlist", "--dump-single-json", "--playlist-end", str(limit * 4), query_url]
    try:
        proc = subprocess.run(cmd, capture_output=True, text=True, timeout=35)
        if proc.returncode != 0:
            return []
        data = json.loads(proc.stdout)
    except Exception:
        return []

    results: list[dict[str, Any]] = []
    cutoff = dt.date.today() - dt.timedelta(days=days) if (mode == "trending" and days) else None

    for entry in data.get("entries") or []:
        vid = entry.get("id")
        title = entry.get("title") or ""
        if not vid or not title or len(vid) != 11:
            continue

        pub_label = entry.get("upload_date") or ""
        if mode == "trending" and days is not None:
            verified_date = False
            if pub_label and len(pub_label) == 8 and pub_label.isdigit():
                try:
                    pub_date = dt.date(int(pub_label[:4]), int(pub_label[4:6]), int(pub_label[6:8]))
                    if cutoff and pub_date < cutoff:
                        continue
                    pub_label = pub_date.isoformat()
                    verified_date = True
                except ValueError:
                    pass
            if not verified_date:
                age = _parse_relative_age_days(str(entry.get("description") or ""))
                if age is None or age > days:
                    continue
                pub_label = (dt.date.today() - dt.timedelta(days=age)).isoformat()

        transcript, lang = _fetch_transcript(vid)
        results.append(
            {
                "video_id": vid,
                "title": title,
                "url": f"https://www.youtube.com/watch?v={vid}",
                "channel": entry.get("channel") or entry.get("uploader") or "",
                "views": entry.get("view_count") or 0,
                "duration_sec": entry.get("duration") or 0,
                "published": pub_label or "all-time",
                "transcript_lang": lang,
                "transcript_excerpt": transcript[:8000],
            }
        )
        if len(results) >= limit:
            break
    return results


def _fetch_google_news(topic: str, mode: str, days: int | None, limit: int = 6) -> list[dict[str, Any]]:
    is_vi = bool(re.search(r"[àáạảãâầấậẩẫăằắặẳẵèéẹẻẽêềếệểễìíịỉĩòóọỏõôồốộổỗơờớợởỡùúụủũưừứựửữỳýỵỷỹđ]", topic, re.I))
    hl, gl, ceid = ("vi", "VN", "VN:vi") if is_vi else ("en-US", "US", "US:en")
    q = f"{topic} when:{days}d" if (mode == "trending" and days) else topic
    url = f"https://news.google.com/rss/search?q={urllib.parse.quote_plus(q)}&hl={hl}&gl={gl}&ceid={ceid}"

    try:
        req = urllib.request.Request(url, headers={"User-Agent": "Mozilla/5.0"})
        with urllib.request.urlopen(req, timeout=15) as resp:
            xml_bytes = resp.read()
        root = ET.fromstring(xml_bytes)
    except Exception:
        return []

    cutoff_dt = dt.datetime.now(dt.timezone.utc) - dt.timedelta(days=days) if (mode == "trending" and days) else None
    articles: list[dict[str, Any]] = []
    for item in root.findall("./channel/item"):
        title = (item.findtext("title") or "").strip()
        link = (item.findtext("link") or "").strip()
        pub_raw = (item.findtext("pubDate") or "").strip()
        src = (item.findtext("source") or "").strip()
        pub_iso = ""
        if pub_raw:
            try:
                parsed = email.utils.parsedate_to_datetime(pub_raw)
                if parsed.tzinfo is None:
                    parsed = parsed.replace(tzinfo=dt.timezone.utc)
                if cutoff_dt and parsed < cutoff_dt:
                    continue
                pub_iso = parsed.date().isoformat()
            except Exception:
                pub_iso = ""
        if mode == "trending" and not pub_iso:
            continue
        articles.append(
            {
                "title": title,
                "url": link,
                "publisher": src or "Google News",
                "published": pub_iso or "all-time",
            }
        )
        if len(articles) >= limit:
            break
    return articles


def _split_chunks(text: str, chunk_chars: int = 25000) -> list[str]:
    if not text:
        return []
    return [text[i : i + chunk_chars] for i in range(0, len(text), chunk_chars)]


def main() -> int:
    parser = argparse.ArgumentParser(description="Fetch Evergreen / Trending(N days) / YouTube URL sources for SecondBrain.")
    parser.add_argument("query", help="Topic, topic with timeframe (e.g. 'tài chính Việt Nam 3 ngày qua'), or YouTube URL")
    parser.add_argument("--mode", choices=["auto", "evergreen", "trending", "youtube_url"], default="auto")
    parser.add_argument("--days", type=int, default=None, help="Explicit timeframe in days (forces trending mode)")
    parser.add_argument("--limit", type=int, default=5, help="Max videos to collect")
    parser.add_argument("--out", default="", help="Optional output JSON file path")
    args = parser.parse_args()

    intent = parse_query_intent(args.query)
    if args.days is not None:
        intent["mode"] = "trending"
        intent["days"] = max(1, args.days)
        intent["time_window"] = f"{intent['days']}d"
    elif args.mode != "auto":
        intent["mode"] = args.mode
        if args.mode == "evergreen":
            intent["days"] = None
            intent["time_window"] = "all-time"
        elif args.mode == "trending" and intent.get("days") is None:
            intent["days"] = 7
            intent["time_window"] = "7d"

    payload: dict[str, Any] = {
        "raw_query": args.query,
        "fetched_at": dt.datetime.now(dt.timezone.utc).isoformat(),
        **intent,
    }

    if intent["mode"] == "youtube_url":
        text, lang = _fetch_transcript(intent["video_id"])
        payload["transcript_lang"] = lang
        payload["transcript_chars"] = len(text)
        payload["chunks"] = _split_chunks(text, chunk_chars=25000)
    else:
        payload["videos"] = _search_youtube(intent["clean_topic"], intent["mode"], intent["days"], limit=args.limit)
        payload["news"] = _fetch_google_news(intent["clean_topic"], intent["mode"], intent["days"], limit=6)

    encoded = json.dumps(payload, ensure_ascii=False, indent=2)
    if args.out:
        with open(args.out, "w", encoding="utf-8") as f:
            f.write(encoded)
        print(
            f"OK mode={intent['mode']} window={intent['time_window']} topic={intent['clean_topic']!r} "
            f"videos={len(payload.get('videos', []))} news={len(payload.get('news', []))} "
            f"chunks={len(payload.get('chunks', []))} -> {args.out}"
        )
    else:
        print(encoded)
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
