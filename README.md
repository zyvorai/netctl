<div align="center">

<img src="docs/assets/hero.svg" width="100%" alt="netctl: network configuration for Linux, one CLI. Links and addresses over netlink, written in Rust.">

[![CI](https://github.com/zyvorai/netctl/actions/workflows/ci.yml/badge.svg)](https://github.com/zyvorai/netctl/actions/workflows/ci.yml)
[![Release](https://img.shields.io/github/v/release/zyvorai/netctl?label=release&color=0071e3)](https://github.com/zyvorai/netctl/releases)
[![License: Zyvor Production Licence v2.0](https://img.shields.io/badge/license-Zyvor_Production_Licence_v2.0-0071e3)](LICENSE)

[Quickstart](#quickstart) &nbsp;·&nbsp; [Install](docs/install.md) &nbsp;·&nbsp; [User docs](docs/user/README.md) &nbsp;·&nbsp; [Documentation](#documentation)

</div>

![How netctl fits together: one CLI over a core manager, with a netlink client underneath](docs/ux/readme-how-it-works.jpg)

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

<a id="installation"></a>Release tarballs and static builds: [docs/install.md](docs/install.md). The latest release (1.1.1) is older than `main` and does not include the undo and restore behaviour described below; build from source to get it.

## What you get

| Feature | What it does |
|---|---|
| **Links and addresses** | `show` (with addresses), `link set` (state, MTU) and `addr add` over netlink. |
| **Declarative apply** | `apply` a YAML or TOML file of interface state, MTU and addresses, with `--dry-run`; `validate` checks a file first. The current state is saved before anything changes. |
| **Profiles, backups and history** | `profile`, `backup` and `history rollback` restore link state, MTU and static addresses; `diff` and `export` compare and save them. |
| **Diagnostics** | `doctor`, and `test` for connectivity, DNS and ping. |
| **Watching** | `tui`, `watch` and `stats`. |
| **Scripting** | JSON output from `show` and `stats`, and shell completions. |

## Undo and restore

`apply`, `history rollback`, `backup restore` and `profile load` save the interfaces they are about to change as a history entry, and change nothing if it cannot be written.

```bash
sudo netctl apply network.yaml
sudo netctl history list
sudo netctl history rollback <id> --dry-run
sudo netctl history rollback <id>
```

- `apply` adds addresses and does not remove any. It checks the whole file first and stops at the first change that fails.
- A rollback, restore or profile load makes link state, MTU and static addresses match the saved state, so it **removes** static addresses added since. It adds before it removes, and carries on past failures without taking anything more from an interface that failed.
- A command that does not finish exits non-zero, lists what was done, what failed and what still differs, and prints the rollback command.
- `rollback` and `backup restore` ask first (`--yes` skips it); `profile load` asks when it would remove an address or bring a link down. All three take `--dry-run`.

History is kept in `$HOME/.config/netctl/history`, so run the rollback as the same user, with the same `sudo` setup, as the change.

## Limits today

- **Routes are not saved or restored.** Removing an address or bringing a link down drops the routes through it, and a rollback does not bring them back. Keep console access when changing the interface you are connected through.
- Nothing reverts by itself: if a change cuts you off, someone has to run the rollback on the host.
- Dynamic (DHCP, SLAAC) and link-local addresses are left alone, and are not restored.
- A restored address gets default attributes: no peer, label, scope or flags.
- Backups and profiles made by netctl 1.1.1 or earlier contain no addresses. Loading one restores link state and MTU, and removes no address.
- `link set` and `addr add` do not record history.
- Changes are made to the running system and do not persist across a reboot.
- There are no commands for routes, DNS settings or the hostname.
- Setting a MAC address is not implemented.

## Documentation

| Topic | Pages |
|---|---|
| Start | [Getting started](docs/user/getting-started.md) · [Install](docs/install.md) |
| Use | [Configuration](docs/user/configuration.md) · [YAML sample](config/network-config.example.yaml) · [TOML sample](config/network-config.example.toml) |
| Project | [Overview](docs/overview.md) · [Enterprise](docs/enterprise.md) · [Issues](https://github.com/zyvorai/netctl/issues) |

netctl is source-available, maintained by **Susant Sahani** · [Zyvor AI Labs](https://zyvor.dev/?utm_source=github&utm_medium=netctl&utm_campaign=readme_footer)

<a id="maturity"></a>

## Donate

Under the [Free Use Addendum](FREE-USE-ADDENDUM.md), evaluation is free for 60 days on any number of nodes (no production use), and use on up to 3 nodes for your own internal operations, production included, is free; beyond that a paid Order is needed. If it helps you, you can donate any amount you like: <https://zyvor.dev/donate>. A donation is voluntary and supports development and maintenance. It is not a purchase: it buys no support, SLA, features, priority or license, and it is not tax-deductible (Zyvor AI Labs Private Limited is a company, not a charity). Support contracts are separate: [sales@zyvor.dev](mailto:sales@zyvor.dev).

## License

**Free, with no order** ([netctl Free Use Addendum](FREE-USE-ADDENDUM.md)): evaluate on any number of nodes for 60 days (no production use), or run up to 3 nodes, production included. This applies where other text here says a paid order is needed.

netctl is source-available under the **[Zyvor Production Licence v2.0](LICENSE)** (SPDX `LicenseRef-Zyvor-Production-2.0`, also in [LICENSES/](LICENSES/LicenseRef-Zyvor-Production-2.0.txt); see [NOTICE](NOTICE)).

- Under the [Free Use Addendum](FREE-USE-ADDENDUM.md), evaluation is free for 60 days on any number of nodes (no production use), and use on up to 3 nodes for your own internal operations, production included, is free; beyond that a paid Order is needed. Buy / get a quote: [zyvor.dev/buy](https://zyvor.dev/buy) · [sales@zyvor.dev](mailto:sales@zyvor.dev).
- **Price:** INR 999 per host per year incl. 18% GST in India; US$10 per host per year excl. tax elsewhere. Buy: [zyvor.dev/buy](https://zyvor.dev/buy). Orders of USD 5,000 or more and quotes are invoiced in USD through Skydo.

**Zyvor Enterprise** adds what production teams ask for: supported releases, deployment and upgrade guidance, priority incident triage, a named technical contact and 24x7 critical intake. Plans and terms: [docs/SUBSCRIPTION-MODEL.md](docs/SUBSCRIPTION-MODEL.md) · [Pricing](https://zyvor.dev/pricing?utm_source=github&utm_medium=netctl&utm_campaign=readme_license) · [sales@zyvor.dev](mailto:sales@zyvor.dev).
