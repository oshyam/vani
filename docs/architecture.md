# Architecture

vani is a Tauri v2 desktop app. React owns the UI. Rust owns audio, inference, storage, and platform operations.

## Layout

- `apps/desktop` — Tauri shell, React windows, commands, events
- `crates/vani-core` — dictation lifecycle
- `crates/vani-audio` — microphone capture and resampling to 16 kHz mono
- `crates/vani-asr` — TinyASR engine, catalog, download, verification
- `crates/vani-vad` — level metering for the notch. Speech VAD runs inside TinyASR
- `crates/vani-storage` — SQLite settings and transcript history
- `crates/vani-platform` — app directories, clipboard paste, permission hints
- `packages/contracts` — shared TypeScript types
- `packages/ui` — small shared React components
- `third_party/tinyasr` — vendored TinyASR source at revision `82df8aaa266baacd80f54f80459028dd24e55b31`

## Runtime

1. The user starts dictation with the global shortcut, tray, or main window.
2. `vani-audio` captures microphone audio off the UI thread.
3. Live partials come from a TinyASR session. The final transcript uses TinyASR's full-context transcription pass.
4. Optional deterministic cleanup runs in `vani-storage`.
5. `vani-platform` copies the text and tries to paste it into the previously focused app.
6. Completed transcripts are saved locally before insertion when history is enabled.

The Dynamic Notch is a second Tauri window. It does not receive raw audio, only level and transcript events.

## Models

The installer does not include TinyASR models. On first launch vani downloads the selected language pack plus `silero-vad`, `tinylid`, and `tinypar` from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR). Downloads are restricted to that Hugging Face repository. Files are gunzipped, hashed, and loaded before they become active.
