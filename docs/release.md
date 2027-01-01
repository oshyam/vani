# Release

Create a public release only after the software is ready to ship.

The current download is an Apple Silicon `vani-macos.dmg` on [GitHub Releases](https://github.com/oshyam/vani/releases). The app bundle is ad-hoc signed and not notarized. Install with `curl -fsSL https://github.com/oshyam/vani/releases/latest/download/install.sh | sh`. That script verifies the disk image, installs `vani.app`, and clears the download quarantine flag. Uninstall with `curl -fsSL https://github.com/oshyam/vani/releases/latest/download/uninstall.sh | sh`. That removes the app and its login item, and keeps local models and history unless `--purge` is passed. Windows and Linux packages are not published yet. The project license is MIT; see `LICENSE`.

Publish one primary download per OS on [https://github.com/oshyam/vani/releases](https://github.com/oshyam/vani/releases):

- Windows: `vani-windows-setup.exe`
- macOS: `vani-macos.dmg`, `install.sh`, `uninstall.sh`
- Linux: `vani-linux.AppImage`
- Optional Linux: `vani-linux.deb`
- `LICENSE` and `NOTICE`

Do not bundle the TinyASR model. Users download the app, launch it, then download the model once inside vani.

Sign and notarize macOS builds. Sign Windows and Linux packages where possible.
