# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run

```bash
cargo build --release          # Production build → target/release/ferrite
cargo build                    # Debug build
cargo check                    # Fast type/borrow check without compiling
cargo clippy                   # Lint
cargo fmt                      # Format
```

Run the server:
```bash
FERRITE_PORT=2222 FERRITE_HOST=0.0.0.0 FERRITE_DB=ferrite.db RUST_LOG=info ./target/release/ferrite
```

Connect (test):
```bash
ssh -p 2222 <username>@localhost   # any username/password accepted
```

## Architecture

Ferrite is an SSH dashboard — users connect via SSH and interact with a shared real-time message board through a TUI.

**Request flow:**

```
SSH Client
  → server.rs   (russh SSH handler — auth, PTY, input routing)
  → session.rs  (per-client async event loop — input parsing, render tick)
  → app.rs      (Message/Effect state machine — pure update logic)
  → state.rs    (SharedState: Arc<Mutex<_>> wrapping SQLite + online users)
  → backend.rs  (custom ratatui Backend — converts draw calls to ANSI for SSH)
  → ui.rs       (Ratatui layout/widgets — Board, Users, Help tabs)
```

**Key files:**
- `src/server.rs` — implements `russh` server traits; spawns one async task per client
- `src/session.rs` — `tokio::select!` loop over SSH input and a 5s render tick; calls `app.update()` and handles effects
- `src/app.rs` — `Message` enum (keystrokes), `Effect` enum (SubmitPost, Quit), `App` struct with `update()` and `refresh_from_state()`
- `src/state.rs` — `SharedState` holds SQLite (`rusqlite` bundled) with `posts` table and an in-memory online-user set
- `src/backend.rs` — implements `ratatui::backend::Backend`; sends ANSI escape sequences through an `mpsc` channel to the SSH channel
- `src/ui.rs` — three-tab TUI: Board (post list + optional compose box), Users, Help (ASCII logo + keybindings)

**Concurrency model:** `Arc<Mutex<SharedState>>` is cloned per connection. Each client runs in its own `tokio::spawn` task. No passwords are validated — the dashboard accepts any SSH credentials.

## Environment Variables

| Variable | Default | Description |
|---|---|---|
| `FERRITE_PORT` | `2222` | Listen port |
| `FERRITE_HOST` | `0.0.0.0` | Bind address |
| `FERRITE_DB` | `ferrite.db` | SQLite database path |
| `RUST_LOG` | — | Log level (`info`, `debug`, `error`) |
