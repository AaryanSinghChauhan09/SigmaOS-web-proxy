# SigmaOS-web-proxy

SigmaOS web proxy manager

**Status:** Implemented · rust · GPL-3.0-or-later

## Component Contract

- **Provides:** `sigmaos-web-proxy`
- **Depends on:** none declared
- **Test evidence:** `GitHub Actions CI workflow present (.github/workflows)`

## Overview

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

## Links

- [Repository](https://github.com/AaryanSinghChauhan09/SigmaOS-web-proxy)
- [README](../README.md) · [AGENTS](../AGENTS.md) · [COMPONENT.toml](../COMPONENT.toml)
- [SigmaOS Fleet Registry](https://github.com/AaryanSinghChauhan09/SigmaOS)
- [SigmaOS Documentation](https://github.com/AaryanSinghChauhan09/SigmaOS/wiki)
