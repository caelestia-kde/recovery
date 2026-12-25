# Contributing to Caelestia Recovery

Thanks for contributing!

## Quick start

```bash
git clone https://github.com/caelestia-kde/recovery
cd recovery
cargo test --locked --workspace
cargo run --bin caelestia-recovery
```

System build dependencies on Linux: Rust (`1.85+` with `rustfmt` and `clippy`), `libwayland-dev` / `wayland`, `libxkbcommon-dev` / `libxkbcommon`, and `pkg-config`.

## Where stuff lives

| Area | Path | Purpose |
| --- | --- | --- |
| Core backend | `crates/recovery-core/` | Systemd control, bounded `journalctl` & log parsing, `shell-doctor.py` runner, ledger & theme loading |
| Desktop UI | `crates/recovery-ui/` | `iced 0.14` application (`Home`, `Logs`, `Doctor`, `System` views and Material 3 components) |
| Policy & CI | `deny.toml`, `.github/workflows/` | License/ban/advisory checks (`ci.yml`) and Cargo-versioned releases (`release.yml`) |

## Pull requests

- **One thing at a time.** Keep each PR focused on a single feature or fix.
- **Use a conventional title.** Start with `feat`, `fix`, `perf`, `docs`, `refactor`, `test`, `ci`, or `chore` (e.g. `fix(logs): deduplicate wrapped warnings`).
- **Show how you tested it.** List commands run and attach screenshots for UI changes.

## Rust & security rules

- **No `unsafe` or panics:** Keep `unsafe_code = "forbid"`. Never use `.unwrap()`, `.expect()`, or `panic!()` outside tests; return `Result<T, E>`.
- **No shell injection:** Pass arguments as arrays to `Command::new`. Never invoke `sh -c` or bare `sudo`.
- **Safe paths & bounds:** Never hardcode `/tmp/`. Reject symlinks on runtime locks and helper scripts, keep opened paths inside allowed roots, and cap file/subprocess reads.
- **No leaked secrets:** Never log credentials, tokens, or full config files.
- **Keep `tokio` non-blocking:** Run heavy or blocking work off async worker threads.

## Pre-PR checks

Run from the repository root before opening a PR (CI runs the same gates in `.github/workflows/ci.yml`):

```bash
cargo fmt --all --check
cargo clippy --workspace --all-targets -- -D warnings
cargo nextest run --locked --workspace
cargo deny check licenses bans sources
cargo audit
```

## Releases

Normal pushes to `main` and `dev` run CI only. Bumping `version` (`X.Y.Z`) under `[workspace.package]` in `Cargo.toml` and merging to `main` triggers `.github/workflows/release.yml` to build `x86_64` and `aarch64` binaries and publish `vX.Y.Z`.
