<div align="center">

<img src="docs/assets/hero.svg" width="100%" alt="netctl: network configuration for Linux, one CLI. Links and addresses over netlink, written in Rust.">

<p align="center"><b>Preview a network change, apply it, and keep a saved state to roll back to.</b></p>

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

<table>
<tr>
<td width="50%" valign="top">

**Links and addresses**<br>
`show` (with addresses), `link set` (state, MTU) and `addr add` over netlink.

</td>
<td width="50%" valign="top">

**Declarative apply**<br>
`apply` a YAML or TOML file of interface state, MTU and addresses, with `--dry-run`; `validate` checks a file first. The current state is saved before anything changes.

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Profiles, backups and history**<br>
`profile`, `backup` and `history rollback` restore link state, MTU and static addresses; `diff` and `export` compare and save them.

</td>
<td width="50%" valign="top">

**Diagnostics**<br>
`doctor`, and `test` for connectivity, DNS and ping.

</td>
</tr>
<tr>
<td width="50%" valign="top">

**Watching**<br>
`tui`, `watch` and `stats`.

</td>
<td width="50%" valign="top">

**Scripting**<br>
JSON output from `show` and `stats`, and shell completions.

</td>
</tr>
</table>

## Undo and restore

`apply`, `history rollback`, `backup restore` and `profile load` save the interfaces they are about to change as a history entry, and change nothing if it cannot be written.

```bash
sudo netctl apply network.yaml
sudo netctl history list
sudo netctl history rollback <id> --dry-run
sudo netctl history rollback <id>
```

> [!WARNING]
> **Routes are not saved or restored**, nothing reverts by itself, and changes do not persist across a reboot. Keep console access when changing the interface you are connected through. Read [all the limits](docs/undo-and-restore.md#limits-today) first.

## Documentation

| Topic | Pages |
|---|---|
| Start | [Getting started](docs/user/getting-started.md) · [Install](docs/install.md) |
| Use | [Undo, restore and limits](docs/undo-and-restore.md) · [Configuration](docs/user/configuration.md) · [YAML sample](config/network-config.example.yaml) · [TOML sample](config/network-config.example.toml) |
| Project | [Overview](docs/overview.md) · [Enterprise](docs/enterprise.md) · [Issues](https://github.com/zyvorai/netctl/issues) |

netctl is source-available, maintained by **Susant Sahani** · [Zyvor AI Labs](https://zyvor.dev/?utm_source=github&utm_medium=netctl&utm_campaign=readme_footer)

<a id="maturity"></a>

## Licence

**Free** on up to 3 nodes for your own use, production included.\
**Free to evaluate** for 60 days on any number of nodes (not for production).\
**Anything else** needs a paid order: [pricing](https://zyvor.dev/pricing) · sales@zyvor.dev

Source-available under the [Zyvor Production Licence v2.0](LICENSE) with the
[Free Use Addendum](FREE-USE-ADDENDUM.md). Those files are the terms; this is a summary.
Earlier releases keep the licence they shipped with.
