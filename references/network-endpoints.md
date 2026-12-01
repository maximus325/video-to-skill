# Network endpoints

The installed skill and `vts-extract` contact the network only for the
video the user named and for pinned release downloads. Nothing else is
fetched. Every download is printed with its URL and sha256, and nothing
is fetched until the user passes `--yes`.

| Purpose | Host | When |
| --- | --- | --- |
| The video the user asked for | The host in that URL, via the pinned yt-dlp binary | `vts-extract extract` on a URL |
| This project's release archive | `github.com/brenoepics/video-to-skill` | Only when the prebuilt `vts-extract` binary is missing |
| yt-dlp release binary | `github.com/yt-dlp/yt-dlp` | Only when a suitable yt-dlp is not already on PATH |
| Windows ffmpeg and ffprobe archive | `github.com/GyanD/codexffmpeg` | Only on Windows, and only when ffmpeg is not already on PATH |
| macOS arm64 ffmpeg and ffprobe archives | `ffmpeg.martin-riedl.de` | Only on Apple silicon, and only when ffmpeg is not already on PATH |
| Whisper weights | `huggingface.co/ggerganov/whisper.cpp` | One pinned model for this machine |
| Voice-activity weights | `huggingface.co/ggml-org/whisper-vad` | When the speech model is installed |
| Optional GUI action models | `huggingface.co` repositories named by `check --fix --actions` | Only when the user asks for `--actions` |

No other host is used. There is no telemetry, no account, and no API key.
Transcription stays on the machine with local Whisper.
