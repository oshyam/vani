# vani

Offline-first desktop dictation for macOS, Windows, and Linux. vani converts speech into text in the active application using locally executed speech recognition powered by TinyASR.

On first launch, vani asks the user to download the TinyASR model once from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR). After that, dictation works offline.

The full product spec is in [PRD.md](PRD.md).

## Status

A macOS Apple Silicon disk image is on [GitHub Releases](https://github.com/oshyam/vani/releases). Windows and Linux installers are not published yet. This build is ad-hoc signed and not notarized.

## Download and run

On an Apple silicon Mac, install the latest release with one command:

```bash
curl -fsSL https://github.com/oshyam/vani/releases/latest/download/install.sh | sh
```

That checks the download, installs vani, and opens it. Other systems use the files on [GitHub Releases](https://github.com/oshyam/vani/releases). The TinyASR model is downloaded once inside the app, not from this page.

### Windows

Windows packages are not published yet. When they are:

1. Download `vani-windows-setup.exe`.
2. Double-click the installer and follow the prompts.
3. Launch vani from the Start menu.
4. On first launch, allow the one-time TinyASR model download.
5. Grant microphone permission, set the shortcut, and start dictating.

### macOS

Apple Silicon only. The app is not notarized yet. The one-line installer checks the download, copies vani into Applications, and clears the download flag so the first open does not need Open Anyway.

```bash
curl -fsSL https://github.com/oshyam/vani/releases/latest/download/install.sh | sh
```

If you already downloaded `install.sh`:

```bash
sh install.sh
```

If you already downloaded `vani-macos.dmg` and `vani-macos.dmg.sha256` into the same folder:

```bash
sh install.sh vani-macos.dmg vani-macos.dmg.sha256
```

Or install by hand:

1. Download `vani-macos.dmg`.
2. Open the `.dmg` and drag vani into Applications.
3. Launch vani from Applications. If macOS blocks the app because it is not notarized, open System Settings, go to Privacy & Security, and choose Open Anyway.
4. On first launch, allow microphone and Accessibility access, download the TinyASR model once, set the shortcut, and start dictating.

To uninstall on macOS:

```bash
curl -fsSL https://github.com/oshyam/vani/releases/latest/download/uninstall.sh | sh
```

That removes `vani.app` and its login item. Local models and transcript history stay in `~/Library/Application Support/vani`. To delete those too:

```bash
curl -fsSL https://github.com/oshyam/vani/releases/latest/download/uninstall.sh | sh -s -- --purge
```

If you already downloaded `uninstall.sh`:

```bash
sh uninstall.sh
```

### Linux

Linux packages are not published yet. When they are:

1. Download `vani-linux.AppImage`.
2. Make it executable, then run it. No extra installer is required.
3. On first launch, allow the one-time TinyASR model download.
4. Grant microphone permission, set the shortcut, and start dictating.

Debian and Ubuntu users may also install `vani-linux.deb` if that file is published.

### After first launch

1. Wait for the TinyASR download from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) to finish and verify.
2. Later launches skip the model download if it is already installed.
3. Focus a text field in another application and use the shortcut to dictate. Toggle starts and stops; Auto stops after a pause. Language is detected automatically unless you turn that off in Settings.
4. After the first successful model download, dictation works offline.

## Making a release

Create a release only after the software is ready to ship.

1. Build signed packages for all three platforms.
2. Publish these files on [GitHub Releases](https://github.com/oshyam/vani/releases):
   - Windows: `vani-windows-setup.exe`
   - macOS: `vani-macos.dmg`, `install.sh`, and `uninstall.sh`
   - Linux: `vani-linux.AppImage`, and `vani-linux.deb` if available
3. Attach checksums, version notes, `LICENSE`, and `NOTICE`.
4. Confirm a Windows, macOS, and Linux user can download one file, install, launch, download the model once, and dictate.

Do not bundle the TinyASR model in the installer.

## What it does

- System-wide dictation through a configurable global shortcut
- One-time TinyASR model download on first launch
- Local speech recognition with no account or cloud API
- Text insertion into the previously active application where supported, with clipboard fallback
- Floating Dynamic Notch for recording feedback and quick controls
- Optional deterministic transcript cleanup
- Local transcript history

## Stack

| Area | Choice |
|---|---|
| Desktop | Tauri v2 |
| Frontend | React, TypeScript, Vite, Tailwind CSS |
| Native backend | Rust |
| Speech recognition | [TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) |
| Audio | CPAL |
| Storage | SQLite |
| Repo | pnpm + Cargo monorepo |

## Architecture

- React owns presentation and user interaction.
- Rust owns audio capture, inference, storage, and platform-specific operations.
- Shared TypeScript contracts define the frontend/backend boundary.
- TinyASR stays behind an internal ASR abstraction.
- Audio capture and inference stay off the UI thread.

Planned layout:

```text
apps/desktop/     Tauri app, React UI, windows
crates/           vani-core, vani-audio, vani-asr, vani-vad, vani-storage, vani-platform
packages/         contracts, ui
```

## Flows

### First launch

```mermaid
flowchart TD
    A[Launch vani] --> B[Explain local speech recognition]
    B --> C{TinyASR model installed?}
    C -->|No| D[Ask user to download TinyASR once]
    D --> E[Download from Hugging Face and verify]
    E --> F{Download OK?}
    F -->|No| D
    F -->|Yes| G[Request microphone and Accessibility permission]
    C -->|Yes| G
    G --> H[Configure global shortcut]
    H --> I[Run microphone and transcription test]
    I --> J[Show notch and finish setup]
```

### Dictation

```mermaid
flowchart TD
    A[User focuses a text field] --> B[Activate shortcut]
    B --> C[Capture foreground target]
    C --> D[Start microphone capture]
    D --> E[Notch shows recording]
    E --> F[Stop via shortcut, notch, or pause in Auto]
    F --> G[Rust completes recognition]
    G --> H{Cleanup enabled?}
    H -->|Yes| I[Deterministic cleanup]
    H -->|No| J[Keep raw transcript]
    I --> K[Insert or copy text]
    J --> K
    K --> L[Save history if enabled]
    L --> M[Notch returns to idle or hides]
```

### Model management

```mermaid
flowchart TD
    A[Launch vani] --> B{Valid local TinyASR model?}
    B -->|No| C[Prompt one-time download]
    C --> D[Download from Hugging Face]
    D --> E{Integrity and compatibility OK?}
    E -->|No| C
    E -->|Yes| F[Store model locally]
    B -->|Yes| F
    F --> G[Reuse model on later launches]
    G --> H[Settings can add, re-download, or remove models]
```

## UML

### Components

```mermaid
flowchart LR
    subgraph UI[React UI]
        Main[Main window]
        Notch[Dynamic Notch]
        Contracts[packages/contracts]
    end

    subgraph Native[Rust]
        Core[vani-core]
        Audio[vani-audio]
        ASR[vani-asr]
        VAD[vani-vad]
        Storage[vani-storage]
        Platform[vani-platform]
        TinyASR[TinyASR]
    end

    Main -->|Tauri commands and events| Core
    Notch -->|Tauri commands and events| Core
    Main --- Contracts
    Notch --- Contracts
    Core --> Audio
    Core --> ASR
    Core --> VAD
    Core --> Storage
    Core --> Platform
    ASR --> TinyASR
```

### Dictation sequence

```mermaid
sequenceDiagram
    actor User
    participant UI as React UI
    participant Core as vani-core
    participant Audio as vani-audio
    participant ASR as vani-asr
    participant Platform as vani-platform
    participant Store as vani-storage

    User->>UI: Activate shortcut
    UI->>Core: start_dictation
    Core->>Platform: Capture foreground app
    Core->>Audio: Start microphone capture
    Core-->>UI: audio_started / audio_level
    Audio->>ASR: Stream audio buffers
    ASR-->>UI: transcript_partial
    User->>UI: Stop recording
    UI->>Core: stop_dictation
    Core->>ASR: Finalise transcription
    ASR-->>Core: transcript_final
    Core->>Platform: Insert or copy text
    Core->>Store: Save transcript
    Core-->>UI: Return to idle
```

### Notch states

```mermaid
stateDiagram-v2
    [*] --> Idle
    Idle --> Recording: shortcut or start
    Recording --> Processing: stop
    Recording --> Idle: cancel
    Processing --> Completed: transcript ready
    Processing --> Error: recognition failed
    Completed --> Idle: timeout or dismiss
    Error --> Recording: retry
    Error --> Idle: dismiss
```

## Privacy

Core dictation runs locally. Audio and transcripts are not sent to a cloud service by default. Raw audio is not stored by default. Network access is used for the one-time TinyASR model download from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).

## References

- TinyASR model: [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR)
- App releases: [https://github.com/oshyam/vani/releases](https://github.com/oshyam/vani/releases)
- License: [LICENSE](LICENSE)
- Product requirements: [PRD.md](PRD.md)

## Development

```bash
pnpm install
pnpm dev
```

See [docs/development.md](docs/development.md) for requirements and tests.

Implementation follows the roadmap in [PRD.md](PRD.md#13-delivery-roadmap). Public downloads are created in Phase 5, after the software is ready. See [Making a release](#making-a-release).

Agent guidance lives in [AGENTS.md](AGENTS.md).
