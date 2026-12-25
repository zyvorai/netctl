<div align="center">

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/social/netctl-banner-dark.png">
  <img src="docs/social/netctl-banner-light.png" width="840" alt="netctl: network configuration for Linux, one CLI. Links and addresses over netlink, written in Rust.">
</picture>

[![CI](https://github.com/zyvorai/netctl/actions/workflows/ci.yml/badge.svg)](https://github.com/zyvorai/netctl/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zyvorai/netctl?label=release&color=0071e3)](https://github.com/zyvorai/netctl/releases)
[![License: Zyvor Production Licence v2.0](https://img.shields.io/badge/license-Zyvor_Production_Licence_v2.0-0071e3)](LICENSE)

[Quickstart](#quickstart) &nbsp;·&nbsp; [Install](docs/install.md) &nbsp;·&nbsp; [User docs](docs/user/README.md) &nbsp;·&nbsp; [Documentation](#documentation)

</div>

![How netctl fits together: one CLI over a core manager, with netlink and systemd D-Bus clients underneath](docs/ux/readme-how-it-works.jpg)

## Quickstart

Needs Linux and a current stable Rust toolchain. Changing the network needs root or `CAP_NET_ADMIN`.

```bash
git clone https://github.com/zyvorai/netctl.git
cd netctl
cargo build --release
sudo cp target/release/netctl /usr/local/bin/
```

Look first, and preview a declarative file before applying it:

```bash
netctl show --json
netctl validate config/network-config.example.yaml
sudo netctl apply --dry-run config/network-config.example.yaml
```

Then make changes, using your own interface names and addresses:

```bash
sudo netctl link set eth0 state up
sudo netctl addr add eth0 192.168.1.100/24
```

<a id="installation"></a>Release tarballs and static builds: [docs/install.md](docs/install.md).

## What you get

| Feature | What it does |
|---|---|
| **Links and addresses** | `show`, `link set` (state, MTU) and `addr add` over netlink. |
| **Declarative apply** | `apply` a YAML or TOML file of interface state, MTU and addresses, with `--dry-run`; `validate` checks a file first. |
| **Profiles and backups** | `profile`, `backup`, `diff` and `export` to save, compare and restore link settings. |
| **Diagnostics** | `doctor`, and `test` for connectivity, DNS and ping. |
| **Watching** | `tui`, `watch` and `stats`. |
| **Scripting** | JSON output from `show` and `stats`, and shell completions. |

## Limits today

- `apply` adds addresses and does not remove any. It takes no backup: run `netctl backup create <name>` first.
- `backup restore` and `profile load` bring back link state and MTU, not addresses.
- `history rollback` does not reapply the saved state yet, so do not rely on it to undo a change.
- There are no commands for routes, DNS settings or the hostname.
- Setting a MAC address with `link set` is not implemented.

## Documentation

| Topic | Pages |
|---|---|
| Start | [Getting started](docs/user/getting-started.md) · [Install](docs/install.md) |
| Use | [Configuration](docs/user/configuration.md) · [YAML sample](config/network-config.example.yaml) · [TOML sample](config/network-config.example.toml) |
| Project | [Overview](docs/overview.md) · [Enterprise](docs/enterprise.md) · [Issues](https://github.com/zyvorai/netctl/issues) |

netctl is source-available, maintained by **Susant Sahani** · [Zyvor AI Labs](https://zyvor.dev/?utm_source=github&utm_medium=netctl&utm_campaign=readme_footer)

<a id="maturity"></a>

## Donate

A 30-day trial is available on request from sales@zyvor.dev (a paid evaluation Order at no charge); production and any other use needs a paid Order under the Zyvor Production Licence v2.0. If it helps you, you can donate any amount you like: <https://zyvor.dev/donate>. A donation is voluntary and supports development and maintenance. It is not a purchase: it buys no support, SLA, features, priority or license, and it is not tax-deductible (Zyvor AI Labs Private Limited is a company, not a charity). Support contracts are separate: [sales@zyvor.dev](mailto:sales@zyvor.dev).

## License

**Free, with no order** ([netctl Free Use Addendum](FREE-USE-ADDENDUM.md)): evaluate on any number of nodes for 60 days (no production use), or run up to 3 nodes, production included. This applies where other text here says a paid order is needed.

netctl is source-available under the **[Zyvor Production Licence v2.0](LICENSE)** (SPDX `LicenseRef-Zyvor-Production-2.0`, also in [LICENSES/](LICENSES/LicenseRef-Zyvor-Production-2.0.txt); see [NOTICE](NOTICE)).

- A 30-day trial is available on request from sales@zyvor.dev (a paid evaluation Order at no charge); production and any other use needs a paid Order under the Zyvor Production Licence v2.0. Buy / get a quote: [zyvor.dev/buy](https://zyvor.dev/buy) · [sales@zyvor.dev](mailto:sales@zyvor.dev).
- **Price:** INR 999 per host per year incl. 18% GST in India; US$10 per host per year excl. tax elsewhere. Buy: [zyvor.dev/buy](https://zyvor.dev/buy). Orders of USD 5,000 or more and quotes are invoiced in USD through Skydo.

**Zyvor Enterprise** adds what production teams ask for: supported releases, deployment and upgrade guidance, priority incident triage, a named technical contact and 24x7 critical intake. Plans and terms: [docs/SUBSCRIPTION-MODEL.md](docs/SUBSCRIPTION-MODEL.md) · [Pricing](https://zyvor.dev/pricing?utm_source=github&utm_medium=netctl&utm_campaign=readme_license) · [sales@zyvor.dev](mailto:sales@zyvor.dev).
