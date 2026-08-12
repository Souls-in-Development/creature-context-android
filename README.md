# Creature Context for Android

Creature Context is a local-first repository-context engine with a deterministic
Rust core and an Android AICore/Gemini Nano integration surface.

The portable Rust core and the model adapter's unavailable fallback can be tested
on a development host. The Android-native path is intentionally described as
incomplete: the Kotlin client binding still contains a `TODO`, the JNI exports
have not been written, and live AICore inference has not been verified on a
device. No resident Android service or metadata writer is claimed.

## Portable development checks

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo test --workspace
cargo build --release
```

See [platform/android/README.md](platform/android/README.md) for the remaining
native seam and [docs/platform-matrix.md](docs/platform-matrix.md) for the exact
capability boundary.
