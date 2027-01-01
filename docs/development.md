# Development

## Requirements

- Node.js 20+
- pnpm 9
- Rust stable
- Platform Tauri prerequisites: [https://v2.tauri.app/start/prerequisites/](https://v2.tauri.app/start/prerequisites/)

## Setup

```bash
pnpm install
pnpm dev
```

`pnpm dev` starts the Vite server and the Tauri app.

## Tests

```bash
cargo test --workspace --exclude tinyasr
pnpm --filter @vani/desktop test
```

## Notes

- TinyASR is vendored under `third_party/tinyasr`. Do not use the crates.io `tinyasr` 0.1.0 package: that publish still carries GPL-3.0 metadata. Current GitHub and Hugging Face sources are Apache-2.0.
- Models are downloaded at runtime and must not be committed.
- PRD section 14 still leaves some product defaults open. Development builds use provisional defaults documented in `vani-storage`.
