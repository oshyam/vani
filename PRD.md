# vani — Product Requirements Document

**Status:** Draft  
**Product:** vani  
**Platforms:** macOS, Windows, and Linux  
**Product type:** Offline-first desktop voice dictation  
**Desktop framework:** Tauri v2  
**Frontend:** React + TypeScript + Vite  
**Native backend:** Rust  
**Speech recognition:** TinyASR ([TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR))  
**Repository:** pnpm + Cargo monorepo

---

## 1. Product Summary

vani is an offline-first desktop dictation application for macOS, Windows, and Linux. It converts speech into text in the user's active application using locally executed speech recognition powered by TinyASR.

On first launch, vani asks the user to download the TinyASR model once from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR). After that download is stored locally, dictation works without another model download.

A configurable floating Dynamic Notch provides recording feedback and quick controls. Users can dictate from anywhere, optionally clean up transcripts, and access their local transcription history.

vani prioritises privacy, low resource usage, responsiveness, and a maintainable cross-platform architecture.

## 2. Product Goals

- Provide system-wide dictation through configurable global shortcuts.
- Run speech recognition locally without requiring an account or cloud API.
- Insert recognised text into the previously active application where supported.
- Provide immediate recording feedback through a floating Dynamic Notch.
- Keep audio capture and inference outside the frontend UI thread.
- Support macOS, Windows, and Linux.
- Keep the application lightweight, secure, and maintainable.
- Make model management straightforward without bundling large models into installers.
- On first launch, prompt for a one-time TinyASR model download, then run offline.

## 3. Non-Goals for MVP

- Cloud-based speech recognition.
- Mandatory accounts or subscriptions.
- Real-time meeting transcription or speaker diarisation.
- Full conversational AI assistant.
- Voice-controlled operating-system automation.
- Mobile or browser versions.
- Mandatory local LLM installation.
- Cloud transcript synchronisation.

## 4. Target Users and Use Cases

### Target users

- Developers and technical professionals.
- People who frequently write messages, emails, and documents.
- Users who prefer voice input or need hands-free text entry.
- Privacy-conscious users who want local processing.

### Primary use cases

- Dictate into supported text fields across applications.
- Draft emails and messages using voice.
- Capture notes without switching applications.
- Use custom vocabulary for names and technical terms.
- Review and reuse previous transcripts.

## 5. MVP Functional Requirements

### 5.1 Dictation

- Register a configurable system-wide shortcut.
- Support push-to-talk, toggle-to-record, and auto-stop after a pause.
- Capture microphone audio through the native Rust layer.
- Display recording feedback immediately after activation.
- Stream partial transcription when supported by the selected ASR engine.
- Finalise transcription when recording stops.
- Apply punctuation and capitalisation through the recognition pipeline.
- Insert or copy the final transcript.
- Provide stop, cancel, and retry actions.
- Handle microphone permission denial and unavailable devices.
- Prevent inference workloads from blocking the UI.

### 5.2 TinyASR Integration

- Integrate TinyASR through its supported Rust/C interface or a compatible native binding.
- Keep inference behind an internal ASR abstraction.
- Use the official TinyASR model repository: [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).
- On first launch, if the required model is missing, ask the user to download it once.
- Download the model to the application data directory, verify integrity, and reuse it on later launches.
- After the one-time download succeeds, dictation must work without network access.
- Load the selected model and reuse it between dictation sessions.
- Support model download, integrity verification, versioning, caching, and removal.
- Download additional language models on demand from the same TinyASR repository.
- Support language selection and automatic language detection where available.
- Use bounded audio buffers and configurable inference thread limits.
- Surface engine and model errors to the frontend.
- Preserve upstream licence notices and model attribution.

**Important:** Validate TinyASR's current API, platform support, model formats, and licensing before implementation. Do not assume all documented capabilities are available through every binding.

### 5.3 Floating Dynamic Notch

Implement the notch as a separate Tauri window with transparent and frameless styling.

**States**

- Idle: compact pill or hidden.
- Recording: waveform and elapsed time.
- Processing: progress indicator.
- Completed: success state and transcript preview.
- Error: clear error message and retry action where possible.

**Interactions**

- Expand and collapse.
- Stop or cancel recording.
- Copy completed transcript.
- Open the main application.
- Avoid stealing focus from the target application during normal dictation.

**Customisation**

- Enable or disable the notch.
- Position: top-centre, top-left, or top-right.
- Size: compact, normal, or expanded.
- Theme: dark, light, or system.
- Animation: off, subtle, or fluid.
- Transparency and corner radius.
- Auto-hide delay.
- Always-on-top behaviour.

**Platform considerations**

- Respect macOS menu bar and physical camera-notch safe areas.
- Handle Windows taskbars, DPI scaling, and multi-monitor layouts.
- Handle Linux panels, compositors, DPI scaling, and multi-monitor layouts.
- Persist position and appearance preferences.
- Avoid obstructing system controls or important application UI.

### 5.4 Text Insertion

- Capture the foreground application before recording starts.
- Insert the final transcript into the previously active application where supported.
- Prefer platform-native insertion methods where reliable.
- Provide clipboard paste as a fallback.
- Preserve and restore clipboard contents where the platform permits.
- Notify users if clipboard restoration fails.
- Handle unsupported fields, permission failures, and focus changes.
- Allow manual copying when automatic insertion is unavailable.

Do not promise universal text insertion compatibility. Validate behaviour across common browsers, editors, terminals, and communication applications.

### 5.5 Text Enhancement

MVP supports two modes:

**Raw**
- Preserve recognised wording.

**Clean**
- Remove configurable filler words.
- Remove obvious repetitions.
- Apply deterministic formatting rules.

Professional, email, and chat formatting can be added after core dictation is stable.

Enhancement must remain optional. Raw and enhanced text should remain distinguishable. Cloud processing must not be required.

Local LLM integration is post-MVP.

### 5.6 Transcript History

- Store transcripts locally using SQLite.
- Support search, view, edit, copy, reuse, and delete.
- Provide delete-all functionality.
- Allow export in a common text format.
- Make history retention configurable.
- Do not store raw audio by default.

### 5.7 Settings

- Global shortcut and activation mode.
- Microphone input device.
- Recognition language and model.
- Automatic language detection, if supported.
- Notch appearance and behaviour.
- Text insertion preferences.
- Text cleanup mode.
- History retention and privacy controls.
- Launch at login.
- Model storage, one-time TinyASR download, and later model management.
- About, version, and licence information.

## 6. User Flows

### 6.1 First Launch

1. Launch vani.
2. Explain that speech recognition runs locally.
3. If the TinyASR model is not installed, ask the user to download it once from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).
4. Download the model, verify it, and store it locally.
5. Request microphone permission when dictation is enabled.
6. Configure the global shortcut.
7. Run a microphone and transcription test.
8. Display the notch and complete setup.

Later launches skip the download prompt when a valid local model is already present.

### 6.2 Dictation

1. User focuses a text field in another application.
2. User activates the configured shortcut.
3. vani captures the foreground target and starts microphone capture.
4. The notch displays recording status and optional live transcription.
5. User stops recording using the shortcut or notch.
6. Rust core completes recognition.
7. Optional deterministic cleanup runs.
8. vani inserts or copies the text.
9. Transcript is saved locally according to history settings.
10. Notch returns to idle or hides.

### 6.3 Model Management

1. First launch prompts a one-time TinyASR download when no valid local model exists.
2. vani downloads the model from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR) to the application data directory.
3. Integrity and compatibility are verified.
4. After a successful download, later launches reuse the local model.
5. User can open model settings to download an additional language model, re-download a missing or corrupt model, or remove unused models.
6. The previous working model remains available until a replacement model passes validation.

## 7. Technical Architecture

### 7.1 Architecture Principles

- Tauri handles the desktop shell and native window lifecycle.
- Rust owns audio capture, inference orchestration, storage, and platform-specific operations.
- React handles presentation and user interaction.
- Shared TypeScript contracts define the frontend/backend boundary.
- Each Rust crate owns a focused responsibility.
- No inference or blocking audio work runs on the UI thread.
- Avoid unnecessary abstractions and dependencies.
- Keep platform-specific code isolated.

### 7.2 Monorepo Structure

```text
vani/
├── apps/
│   └── desktop/
│       ├── src/
│       │   ├── app/
│       │   ├── components/
│       │   ├── features/
│       │   │   ├── dictation/
│       │   │   ├── notch/
│       │   │   ├── history/
│       │   │   ├── settings/
│       │   │   └── models/
│       │   ├── hooks/
│       │   ├── lib/
│       │   ├── stores/
│       │   └── styles/
│       │
│       ├── src-tauri/
│       │   ├── capabilities/
│       │   ├── icons/
│       │   ├── permissions/
│       │   ├── src/
│       │   │   ├── commands/
│       │   │   ├── events/
│       │   │   ├── windows/
│       │   │   ├── state/
│       │   │   ├── lib.rs
│       │   │   └── main.rs
│       │   ├── build.rs
│       │   ├── Cargo.toml
│       │   └── tauri.conf.json
│       │
│       ├── package.json
│       └── vite.config.ts
│
├── crates/
│   ├── vani-core/
│   ├── vani-audio/
│   ├── vani-asr/
│   ├── vani-vad/
│   ├── vani-storage/
│   └── vani-platform/
│
├── packages/
│   ├── contracts/
│   └── ui/
│
├── docs/
│   ├── architecture.md
│   ├── development.md
│   ├── privacy.md
│   └── release.md
│
├── scripts/
├── Cargo.toml
├── package.json
├── pnpm-workspace.yaml
├── rust-toolchain.toml
├── .gitignore
└── README.md
```

### 7.3 Component Responsibilities

| Component | Responsibility |
|---|---|
| `apps/desktop` | Tauri application, React UI, windows, app lifecycle |
| `vani-core` | Dictation orchestration and domain logic |
| `vani-audio` | Microphone capture, resampling, audio buffers |
| `vani-asr` | TinyASR integration, inference, model lifecycle |
| `vani-vad` | Voice activity detection |
| `vani-storage` | SQLite, transcript history, settings persistence |
| `vani-platform` | macOS, Windows, and Linux-specific functionality |
| `packages/contracts` | Shared TypeScript types and schemas |
| `packages/ui` | Reusable React components |

Avoid splitting every small utility into a crate. Create boundaries around independently testable responsibilities.

### 7.4 Frontend Stack

| Area | Technology |
|---|---|
| Desktop framework | Tauri v2 |
| UI | React |
| Language | TypeScript |
| Build tool | Vite |
| Package manager | pnpm |
| Styling | Tailwind CSS |
| Components | Selective shadcn/ui usage |
| UI state | Zustand |
| Validation | Zod |
| Testing | Vitest and Playwright where appropriate |

Use lazy loading for settings, history, and other non-critical screens.

### 7.5 Rust Stack

| Area | Technology |
|---|---|
| Desktop backend | Tauri v2 |
| Language | Rust |
| Audio capture | CPAL |
| Speech recognition | TinyASR |
| VAD | Silero VAD, subject to integration validation |
| Database | SQLite |
| Async orchestration | Tokio where appropriate |
| Serialization | Serde |
| Error handling | Typed application errors |

Use Rust worker threads or asynchronous tasks for audio and inference workloads. Do not hold locks across long-running inference operations.

### 7.6 Workspace Configuration

Use a Cargo workspace for Rust crates and pnpm workspaces for frontend packages.

Root `Cargo.toml`:

```toml
[workspace]
resolver = "2"
members = [
    "apps/desktop/src-tauri",
    "crates/vani-core",
    "crates/vani-audio",
    "crates/vani-asr",
    "crates/vani-vad",
    "crates/vani-storage",
    "crates/vani-platform",
]
```

Root `pnpm-workspace.yaml`:

```yaml
packages:
  - "apps/*"
  - "packages/*"
```

Keep workspace dependencies explicit and avoid circular crate or package dependencies.

### 7.7 Frontend and Backend Communication

Use Tauri commands for request-response operations and Tauri events or channels for streaming updates.

**Command examples**

- `start_dictation`
- `stop_dictation`
- `cancel_dictation`
- `get_engine_status`
- `list_models`
- `download_model`
- `activate_model`
- `remove_model`
- `update_settings`
- `get_transcript_history`
- `delete_transcript`

**Event examples**

- `audio_started`
- `audio_level`
- `transcript_partial`
- `transcript_final`
- `engine_processing`
- `engine_error`
- `model_download_progress`

Requirements:

- Use typed request and response structures.
- Validate incoming command arguments.
- Avoid exposing arbitrary filesystem or shell access.
- Keep frontend contracts synchronised with backend changes.
- Handle command failures and event subscription cleanup.
- Do not send high-frequency audio data through the UI unless required.

### 7.8 TinyASR Abstraction

Define an internal ASR interface so the rest of the application does not depend directly on TinyASR implementation details.

Responsibilities:

- Initialise the recognition engine.
- Load and unload models.
- Accept audio input.
- Return partial results where supported.
- Return final transcription.
- Expose engine status and errors.

Keep model lifecycle separate from dictation session lifecycle. A loaded model should be reused across sessions whenever possible.

Prefer direct Rust integration if TinyASR provides a stable supported interface. Introduce a separate worker process only if crash isolation or native dependency constraints justify the additional complexity.

## 8. Security and Privacy

- Process audio locally by default.
- No audio or transcript telemetry by default.
- No mandatory account or cloud dependency.
- Network access is required only for the one-time TinyASR model download from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR), plus any later user-requested model downloads.
- Use least-privilege Tauri capabilities.
- Separate capabilities for the main and notch windows.
- Apply a strict Content Security Policy.
- Do not load remote executable content.
- Validate all command inputs.
- Avoid broad filesystem and shell permissions.
- Store data in OS-appropriate application directories.
- Provide controls to delete transcripts and downloaded models.
- Keep raw audio ephemeral by default.
- Document third-party dependencies and licences.
- Sign and notarise macOS builds.
- Sign Windows installers where possible.
- Sign Linux packages where possible.

## 9. Performance Requirements

These are engineering targets to validate on representative hardware, not guaranteed results.

| Metric | Target |
|---|---|
| Recording UI response | Under 100 ms |
| Cold application launch | Under 2 seconds on reference hardware |
| Idle CPU | Near 0% |
| UI responsiveness | No inference-related blocking |
| Recognition speed | Faster than real time on supported reference hardware |
| Model lifecycle | Reuse loaded model between sessions |
| Audio buffering | Bounded memory usage |
| Installer | Aim for under 100 MB before optional models |

### Performance Guidelines

- Build Rust release binaries with appropriate optimisation.
- Benchmark Apple Silicon, Intel macOS, representative Windows hardware, and representative Linux hardware.
- Limit inference threads to avoid starving other application work.
- Batch partial transcript UI updates.
- Lazy-load settings and history.
- Avoid unnecessary animation and waveform dependencies.
- Keep model files outside the application bundle.
- Measure packaged builds rather than relying only on development measurements.
- Avoid unnecessary frontend dependencies and runtime overhead.

## 10. Platform Requirements

### macOS

- Microphone permission handling.
- Global shortcut registration.
- Menu bar or tray integration.
- Login launch support.
- Accessibility permission guidance for text insertion where required.
- Safe notch placement around menu bar and camera notch.
- Transparent and always-on-top window validation.
- Signed and notarised distribution.

### Windows

- Microphone permission handling.
- Global shortcut registration.
- System tray integration.
- Startup registration.
- Clipboard and native input fallback.
- Multi-monitor and DPI-aware notch positioning.
- Transparent and always-on-top window validation.
- Signed installer where possible.

### Linux

- Microphone permission handling.
- Global shortcut registration.
- System tray or status-area integration.
- Autostart registration.
- Clipboard and native input fallback.
- Multi-monitor, compositor, and DPI-aware notch positioning.
- Transparent and always-on-top window validation.
- Signed packages where possible.

Validate text insertion and window behaviour across supported OS versions. Do not claim universal application compatibility.

## 10.1 Release and distribution

A public release is created only after the software is ready to ship. The goal is a simple user path: download one file for the user's operating system, install or run it, launch vani, download the TinyASR model once, and dictate.

The TinyASR model is not bundled in the app download. Users get the app from the release page, then get the model on first launch from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).

**Download location**

- Official builds are published on [https://github.com/oshyam/vani/releases](https://github.com/oshyam/vani/releases).
- Each release includes one primary download per platform, checksums, version notes, and licence notices.
- File names must make the operating system obvious.

**Required downloads**

| User | Primary download | User steps |
|---|---|---|
| Windows | `vani-windows-setup.exe` | Download, double-click, finish the installer, launch vani |
| macOS | `vani-macos.dmg` | Download, open the `.dmg`, drag vani to Applications, launch vani |
| Linux | `vani-linux.AppImage` | Download, make executable, run vani |

Linux may also ship `vani-linux.deb` for Debian and Ubuntu. The AppImage remains the default Linux download because it does not require a package manager.

**Release checklist**

- Build Windows, macOS, and Linux packages from the same version.
- Sign and notarise the macOS `.dmg`.
- Sign the Windows `.exe` installer where possible.
- Sign Linux packages where possible.
- Keep each app download under 100 MB before the TinyASR model download.
- Verify the user path on all three platforms: download, install or run, launch, one-time model download, dictate.
- Document the update strategy with the first public release.

Until the first public release, no installer is available.

## 11. Error Handling

Handle and communicate:

- Microphone permission denied.
- No microphone available.
- Input device disconnected during recording.
- Global shortcut unavailable or conflicting.
- Model missing, corrupt, or incompatible.
- Model download interrupted.
- ASR engine initialisation failure.
- Recognition failure or empty transcript.
- Target application lost focus.
- Text insertion permission denied.
- Clipboard restoration failure.
- Database or storage failure.
- Unexpected application shutdown.

Errors must be actionable. A completed transcript must not be silently discarded.

## 12. Testing and Acceptance Criteria

### MVP Acceptance Criteria

- User can install and launch vani on supported macOS, Windows, and Linux versions.
- On first launch, vani asks the user to download the TinyASR model once from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).
- After that download succeeds, later launches skip the prompt and dictation works offline.
- User can configure and invoke a global shortcut.
- User can record speech and receive a TinyASR transcript without network access after model installation.
- Recording and processing states are visible in the notch.
- User can customise notch visibility, position, size, theme, and animation.
- User can insert or manually copy the final transcript.
- User can search, copy, and delete local history.
- Application remains responsive during recording and inference.
- Model download interruption and corrupt model files are handled safely.
- Microphone and text-insertion permission failures are explained.
- Raw audio is not retained by default.
- Packaged builds pass platform smoke tests.

### Test Coverage

- Unit tests for domain logic, settings, and transcript processing.
- Rust tests for audio lifecycle, model lifecycle, and error paths.
- Frontend tests for UI states and interactions.
- Integration tests for Tauri command and event contracts.
- End-to-end tests for shortcut, recording, stop, and insertion.
- Manual compatibility tests across common applications.
- Performance tests on reference hardware.
- Offline tests with network disabled after model download.
- Multi-monitor and display-scaling tests.
- Security tests for Tauri capabilities and command validation.

## 13. Delivery Roadmap

### Phase 1 — Technical Feasibility

- Initialise the Tauri v2 monorepo.
- Validate TinyASR on macOS, Windows, and Linux using models from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).
- Verify the first-launch one-time model download, local storage, and offline reuse.
- Verify microphone capture and inference.
- Validate language and model support.
- Benchmark accuracy, latency, memory, and CPU.
- Prove text insertion on macOS, Windows, and Linux.
- Validate global shortcuts and transparent floating windows.

**Exit condition:** Reliable local transcription and text insertion demonstrated on macOS, Windows, and Linux.

### Phase 2 — Core Application

- Tauri application shell.
- Main window and floating notch.
- Global shortcuts and tray integration.
- Microphone capture and dictation lifecycle.
- TinyASR integration.
- Model management.
- Text insertion and clipboard fallback.
- Basic settings and error handling.

**Exit condition:** Complete offline dictation workflow on macOS, Windows, and Linux.

### Phase 3 — MVP Completion

- Notch customisation.
- Local transcript history.
- SQLite storage.
- Deterministic cleanup modes.
- Custom vocabulary where supported.
- Model management improvements.
- Performance and compatibility testing.

**Exit condition:** Stable, usable offline-first application.

### Phase 4 — Enhancements

- Professional, email, and chat formatting.
- Improved language detection.
- Optional local LLM integration.
- Additional model support.
- Advanced history and export options.

**Exit condition:** Enhancements do not make core dictation dependent on cloud services.

### Phase 5 — Release

- Finish the software, then publish a public release.
- Windows users download `vani-windows-setup.exe`.
- macOS users download `vani-macos.dmg`.
- Linux users download `vani-linux.AppImage`, with `vani-linux.deb` optional.
- Publish those files on [https://github.com/oshyam/vani/releases](https://github.com/oshyam/vani/releases).
- Signing and notarisation.
- Update strategy.
- Compatibility and performance QA.
- Documentation and licence notices.
- Reproducible release pipeline.

**Exit condition:** A Windows, macOS, and Linux user can each download one file, install or run vani, download the TinyASR model once, and dictate.

## 14. Open Decisions

Resolve during technical feasibility:

- Minimum supported macOS, Windows, and Linux versions.
- Exact TinyASR language pack or packs for first release from [https://huggingface.co/TelegramMessenger/TinyASR](https://huggingface.co/TelegramMessenger/TinyASR).
- Whether live partial transcription is enabled by default.
- Whether the notch is visible by default or only during dictation.
- Default shortcut and conflict-resolution behaviour.
- Text insertion strategy per operating system.
- History retention default.
- Whether local LLM enhancement ships in the first public release.

Resolved:

- The application manages the one-time TinyASR model download from Hugging Face.

## 15. Product Principles

1. **Local-first:** Core dictation works without cloud services.
2. **Fast:** Shortcut-to-recording feedback is immediate.
3. **Quiet:** The application stays out of the user's way.
4. **Reliable:** Never silently lose a completed transcript.
5. **Lean:** Avoid unnecessary dependencies, bundled models, and background work.
6. **Secure:** Isolate frontend permissions and validate every native boundary.
7. **Maintainable:** Keep Rust crates and frontend packages focused and independently testable.
8. **Cross-platform:** Treat macOS, Windows, and Linux as first-class targets.
9. **Honest:** Clearly disclose platform permissions and compatibility limitations.

---

**Architecture decision:** Tauri v2 + React + TypeScript + Vite + Rust Cargo workspace + pnpm monorepo. Rust owns native functionality and inference; React owns the UI; TinyASR remains behind an internal ASR abstraction.