"""Optional Vercel function. Only model files are fetched from Hugging Face."""
import hashlib
import io
import json
import os
import tempfile
import threading
import time
import wave
from functools import lru_cache
from http.server import BaseHTTPRequestHandler
from pathlib import Path
from urllib.request import urlopen

BASE = "https://huggingface.co/rhasspy/piper-voices/resolve/main/en/en_US/ljspeech/medium/"
NAME = "en_US-ljspeech-medium.onnx"
DIGESTS = {"": "6f52a751e2349abe7a76735eb09dc1875298c77ea2342ffd2fef79ff81b87f22", ".json": "141d612cc0a95ed7efc1ca936b845c2364967f2e9217c5dbfcf69fc4d6c65860"}
LOCK = threading.Lock()
RETRY_AT = 0


@lru_cache(maxsize=1)
def get_voice():
    from piper import PiperVoice
    from piper.config import PiperConfig
    import onnxruntime as ort

    root = Path(tempfile.gettempdir()) / "pharmacy-piper-v1"
    root.mkdir(exist_ok=True)
    for suffix, expected in DIGESTS.items():
        target = root / (NAME + suffix)
        if not target.exists():
            with urlopen(BASE + target.name, timeout=18) as response:
                data = response.read(75_000_000)
            if hashlib.sha256(data).hexdigest() != expected:
                raise ValueError("model integrity check failed")
            with tempfile.NamedTemporaryFile(dir=root, delete=False) as tmp:
                tmp.write(data)
            os.replace(tmp.name, target)
    opts = ort.SessionOptions()
    opts.intra_op_num_threads = 2
    opts.inter_op_num_threads = 1
    return PiperVoice(config=PiperConfig.from_dict(json.loads((root / (NAME + ".json")).read_text())),
                      session=ort.InferenceSession(str(root / NAME), opts, providers=["CPUExecutionProvider"]))


def synthesize(text):
    global RETRY_AT
    if not LOCK.acquire(timeout=0.3):
        raise RuntimeError("busy")
    try:
        if time.monotonic() < RETRY_AT:
            raise RuntimeError("voice unavailable")
        try:
            voice = get_voice()
        except Exception:
            RETRY_AT = time.monotonic() + 60
            raise
        buffer = io.BytesIO()
        with wave.open(buffer, "wb") as wav:
            voice.synthesize_wav(text, wav)
        audio = buffer.getvalue()
        if not 44 < len(audio) < 4_000_000:
            raise ValueError("invalid audio")
        return audio
    finally:
        LOCK.release()


class handler(BaseHTTPRequestHandler):
    def reply(self, status, audio=b""):
        self.send_response(status)
        self.send_header("Content-Type", "audio/wav" if audio else "text/plain")
        self.send_header("Cache-Control", "private, no-store")
        self.send_header("Content-Length", str(len(audio)))
        self.end_headers()
        if audio:
            self.wfile.write(audio)

    def do_POST(self):
        if self.headers.get("Sec-Fetch-Site", "same-origin") != "same-origin":
            return self.reply(403)
        if self.headers.get_content_type() != "application/json":
            return self.reply(415)
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size <= 2048:
                return self.reply(413)
            data = json.loads(self.rfile.read(size))
            text = data.get("text") if isinstance(data, dict) else None
            if not isinstance(text, str) or not text.strip() or len(text) > 240:
                return self.reply(400)
        except (ValueError, RecursionError):
            return self.reply(400)
        try:
            audio = synthesize(text)
        except Exception:
            return self.reply(503)
        self.reply(200, audio)
