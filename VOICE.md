# Pharmacy read-aloud

Use **Listen** on a completed reply or switch **Read replies** on for this page session. Tap the same playback control to stop. The text response does not wait for speech. Playback stops on new questions, dictation, chat close, reset, and page hiding.

The website posts short answer excerpts to its own /api/tts endpoint for playback. Do not include patient identifiers. The endpoint does not store speech or transcripts. Only static model downloads contact Hugging Face. Output is an aid for reading, and spoken drug names, numbers and units can be inaccurate. Consult the written response and verify with pharmacy.

## Deployment

Deploy the root requirements.txt and api/tts.py with the Vercel Python runtime. No Hugging Face token is required. The first audio request per cold instance downloads a roughly 61 MiB ONNX voice into temporary storage. Hash mismatches fail closed. Speech generation consumes server compute. Set platform request limits for /api/tts before exposing it to heavy traffic. No distributed rate limiter is included.

The browser tries an English local device voice if the endpoint fails or takes more than 4.5 seconds. If none is available or autoplay is blocked, use Retry audio. The Node-only local server has no Python route. For a full local test use Vercel dev with Python 3.12. Run node verify-tts.cjs, node verify-voice.cjs and node verify-pharmacy-references.cjs for regression checks.

## Components

- [Piper](https://pypi.org/project/piper-tts/1.3.0/) runs on the server.
- [LJ Speech medium voice and model card](https://huggingface.co/rhasspy/piper-voices/tree/main/en/en_US/ljspeech/medium) from rhasspy/piper-voices.
