# Ferrite

An SSH dashboard built in Rust. Users connect over SSH and can browse posts, write new messages, and see who's online — all in a terminal UI.

## Building

```bash
cargo build --release
```

The binary will be at `target/release/ferrite`.

## Running

```bash
# Run with defaults (port 2222, bind 0.0.0.0, ferrite.db in current dir)
./target/release/ferrite

# Or configure via environment variables
FERRITE_PORT=2222 FERRITE_HOST=127.0.0.1 FERRITE_DB=/data/ferrite.db ./target/release/ferrite
```

Enable logging with `RUST_LOG`:

```bash
RUST_LOG=info ./target/release/ferrite
```

## Connecting

```bash
ssh -p 2222 yourname@localhost
```

Any username/password combination is accepted (open access). Your username is displayed next to your posts.

## Keybindings

| Key       | Action                        |
|-----------|-------------------------------|
| Tab       | Switch between tabs           |
| n         | New post (on Board tab)       |
| Enter     | Submit post                   |
| Esc       | Cancel composing / Quit       |
| q         | Quit                          |
| Up / Down | Scroll posts                  |

## Environment Variables

| Variable       | Default      | Description                          |
|----------------|--------------|--------------------------------------|
| `FERRITE_PORT` | `2222`       | TCP port the SSH server listens on   |
| `FERRITE_HOST` | `0.0.0.0`   | Address to bind to                   |
| `FERRITE_DB`   | `ferrite.db` | Path to the SQLite database file     |
| `RUST_LOG`     | (unset)      | Log level (`info`, `debug`, `error`) |

## systemd Setup

1. Create a system user:

   ```bash
   sudo useradd -r -s /usr/sbin/nologin -d /var/lib/ferrite ferrite
   sudo mkdir -p /var/lib/ferrite
   sudo chown ferrite:ferrite /var/lib/ferrite
   ```

2. Install the binary:

   ```bash
   sudo cp target/release/ferrite /usr/local/bin/ferrite
   ```

3. Install the service file:

   ```bash
   sudo cp ferrite.service /etc/systemd/system/
   sudo systemctl daemon-reload
   sudo systemctl enable --now ferrite
   ```

4. Check status:

   ```bash
   sudo systemctl status ferrite
   sudo journalctl -u ferrite -f
   ```
