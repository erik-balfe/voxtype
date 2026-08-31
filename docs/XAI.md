# xAI Grok Speech-to-Text

Voxtype can send a finished take to [xAI Grok STT](https://docs.x.ai/docs) (`POST https://api.x.ai/v1/stt`) instead of a local Whisper model. Audio leaves the machine. Use a local engine if that is not acceptable.

This is **batch** dictation: record, stop, upload, paste/copy. It is not live captions.

## Auth (pick one)

### API key (console.x.ai)

```toml
engine = "xai"

[xai]
api_key = "xai-..."
```

Or `VOXTYPE_XAI_API_KEY` / `XAI_API_KEY` / `--xai-api-key`.

### SuperGrok / X Premium+ (device code)

```bash
voxtype setup xai --login
voxtype config set engine xai
```

Tokens are stored only under Voxtype's data dir (`$XDG_DATA_HOME/voxtype/xai-oauth.json`, mode 0600). Device-code OAuth uses the public grok-cli client id (`b1a00492-073a-47ea-816f-4c329264a828`) until Voxtype has its own xAI app. Refresh/token URLs are restricted to `auth.x.ai` / `accounts.x.ai`.

```bash
voxtype setup xai --status
voxtype setup xai --logout
```

## Language

Leave `[xai] language` unset (or `auto`) to autodetect (English + Russian, etc.). xAI requires a language code when inverse-text-normalization (`format = true`) is on, so autodetect does not send `format`.

```toml
[xai]
language = "en"   # enables format=true ITN
format = true
```

## Restart

`systemctl --user restart voxtype` after changing engine or credentials.
