# SigmaOS-web-proxy

> SigmaOS web proxy manager

Manages HTTP/HTTPS proxy configuration for SigmaOS — per-user and
system-wide proxy profiles, PAC/script support, and environment export
(`http_proxy`/`https_proxy`/`no_proxy`).

## Details

- **Kind:** binary (`sigmaos_web_proxy`)
- **Language:** Rust
- **Maturity:** implemented — see `COMPONENT.toml`
- **License:** GPL-3.0-or-later

## Build & Test

```sh
cargo build --release
cargo test
cargo clippy -- -D warnings
cargo fmt --check
```

## Usage

```sh
sigmaos-web-proxy <add|list|remove|enable|disable|set-port> [name] [url]
sigmaos-web-proxy --help
```

## What's next

- Harden edge cases, extend differential tests against the reference behavior, and wire the component into the ISO image / dependent suites.
- Agent entry points: `AGENTS.md` (rules), `STATUS.md` (current state + fleet connections), `COMPONENT.toml` (contract), `wiki/` (full docs).

## See Also

- [SigmaOS-network-config](https://github.com/AaryanSinghChauhan09/SigmaOS-network-config)
- [SigmaOS-firewall](https://github.com/AaryanSinghChauhan09/SigmaOS-firewall)
