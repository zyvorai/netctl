# netctl overview

What it is for, Enterprise options and the related projects.

[Back to the README](https://github.com/zyvorai/netctl#readme)

## Why netctl

| When this happens… | netctl gives you… |
|---|---|
| Every host change is a string of `ip` commands nobody can review | **`netctl apply`** a YAML or TOML file, with `--dry-run` first and `validate` offline |
| A change goes wrong and nobody remembers the previous state | **`netctl history rollback`** after `apply`, and named **`netctl backup`** create / restore / export, for link state, MTU and static addresses (not routes) |
| You switch between known-good setups (lab, bench, maintenance) | **`netctl profile`** save, load, list and show, and `diff` a profile against `current` |
| "Is it the network or the host?" takes an hour | **`netctl doctor`** diagnostics and **`netctl test`** for connectivity, DNS and ping |
| Scripts scrape human-readable output | **`--json`** on `show`, JSON `stats`, and `export` to YAML, TOML or JSON |
| You want to watch interfaces while you work | **`netctl tui`** dashboard and **`netctl watch`** with a refresh interval |


![Capabilities at a glance: Configure, Declare, Save and compare, Observe](ux/readme-capabilities.jpg)

## Enterprise

| | Enterprise ([zyvor.dev](https://zyvor.dev/?utm_source=github&utm_medium=netctl&utm_campaign=readme_edition)) |
|---|---|
| **Support** | SLA, [sales@zyvor.dev](mailto:sales@zyvor.dev), professional services |
| **Scope** | CLI and declarative apply, supported rollouts with netevd and cloud-netconfig |
| **Platform** | Full Zyvor networking and migration stack |
| **Features** | Link and address management, declarative YAML/TOML apply, `doctor` diagnostics, TUI, shell completions; Same feature set, operated at fleet scale with SLA-backed support |

| | |
|---|---|
| **Demo** | [zyvor.dev/demo](https://zyvor.dev/demo?utm_source=github&utm_medium=netctl&utm_campaign=readme_edition) |
| **ROI** | [zyvor.dev/roi](https://zyvor.dev/roi?utm_source=github&utm_medium=netctl&utm_campaign=readme_edition) |
| **Pricing** | [zyvor.dev/pricing](https://zyvor.dev/pricing?utm_source=github&utm_medium=netctl&utm_campaign=readme_edition) |
| **Contact** | [zyvor.dev/contact](https://zyvor.dev/contact?utm_source=github&utm_medium=netctl&utm_campaign=readme_edition) · [sales@zyvor.dev](mailto:sales@zyvor.dev) |

Enterprise covers SLAs and the full stack with [netevd](https://github.com/zyvorai/zyvor-netevd) and [cloud-netconfig](https://github.com/zyvorai/zyvor-cloud-netconfig) → contact Zyvor (not GitHub Issues). Details: [docs/enterprise.md](enterprise.md).

## Part of the Zyvor stack

| Product | Role next to netctl |
|---|---|
| **netctl** | Network configuration CLI for Linux: links and addresses over netlink |
| **[netevd](https://github.com/zyvorai/zyvor-netevd)** | Pairs with netctl: turns netlink and opt-in eBPF events into hook scripts, policy routing, a REST API and metrics |
| **[cloud-netconfig](https://github.com/zyvorai/zyvor-cloud-netconfig)** | Pairs with netctl on cloud VMs: secondary IPs and policy routing from cloud metadata |
| **[Netra](https://github.com/zyvorai/zyvor-netra)** | Next to netctl: eBPF network observability and emergency network control for Linux and Kubernetes |

Enterprise rollouts cover netctl together with netevd and cloud-netconfig. All projects: [zyvorai](https://github.com/zyvorai).
