# Nako's hearing and voice

When speaking, Nako **makes sounds** rather than saying words: two or three soft notes at the start of each sentence, then silence while typing.
It has four sound profiles (drop, glass, wood, whisper), and at night everything plays quieter except alarms. This is computed by `nakar voice chat` and configured in Settings › Mascot › How it sounds. Reading aloud with a real voice is separate and turned off by default.

Nako listens and speaks **completely offline**. `nakar voice` handles the work in Rust, and `voice/voice.c` is a minimal wrapper over
[sherpa-onnx](https://github.com/k2-fsa/sherpa-onnx), loaded only when the user uses voice features.

- **Push to talk** (`Meta+H`, or the microphone button in its speech bubble): listens for a single phrase until silence. This is the default.
- **Wake word** ("hey Nako, open Gallery"): off by default. While enabled, the microphone stays open, an indicator appears
  in the bar, and the engine uses around 400 MB of memory. Anything that does not start with its name is discarded without leaving the process.
- Spoken input goes through `nakar understand` and `base/Orders.qml`, just like typed input: nothing can be done by voice that cannot be done
  by typing, and destructive actions still ask for confirmation. Voice commands are ignored while the session is locked.
- Audio is never saved to disk. It lives in memory only for the duration of the phrase.

## Downloadable models

None of this ships on the ISO. Models are downloaded on demand, verified against their SHA-256 checksum, and stored in
`~/.local/share/nakar/voice/`. The catalog lives in `rust/voice/src/packages.rs`.

| | What it is | Size | License |
|---|---|---|---|
| Speech recognition | NVIDIA Canary 180M Flash (Spanish and English) and Silero VAD | 154 MB | CC BY 4.0 and MIT |
| Clara, Aldo | Piper, Mexico | 21 MB | Apache 2.0 and Unlicense |
| David | Piper, Spain | 21 MB | CC0 |
| Kristin, Norman | Piper, United States | 21 MB | Public domain |

To add a voice to the catalog, its license must allow redistribution. Voices cloned from a real person without permission are not accepted.

## Other voices

- **A custom Piper voice**: `nakar voice add my-voice.onnx` (with its matching `my-voice.onnx.json` alongside it).
- **An external service**: ElevenLabs or anything compatible with OpenAI's `/v1/audio/speech` endpoint, including a self-hosted server. It only
  receives the text Nako is about to say, never what it hears. The API key is stored via `nakar voice key` in a file readable only by the
  user. If the service fails to respond, Nako falls back to the local voice.

## `nakar voice engine`

Started by `base/Voice.qml` and automatically shut down after two minutes of inactivity. It communicates over newline-delimited JSON; commands and events are documented at the
top of `rust/voice/src/engine.rs`. For testing, `NAKAR_VOICE_MICRO` and `NAKAR_VOICE_SPEAKER` are commands that act as a virtual microphone
(outputting raw 16 kHz f32 audio) and speaker, and `tests/base/rehearsal/voice.sh` provides a full mock engine.
