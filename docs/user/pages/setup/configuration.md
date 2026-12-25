# Configuration

## Purpose

YAML/TOML declarative config format and backends.

## How to get there

- Topic id: `configuration`
- Section: **Setup → Configuration**

## Guide

netctl's config surface is the file you pass to `apply` — a YAML or TOML list of interfaces, each with a state, an MTU and addresses.

## Config file format

```bash
sudo netctl apply config/network-config.example.yaml
```

The example file in the repo (`config/network-config.example.yaml`) is the starting point — copy and edit it for your host's interfaces. TOML is also accepted.

## Safety around `apply`

- `apply --dry-run` lists the changes without making them.
- The whole file is checked first. An invalid value or a missing interface means nothing is changed.
- Before changing anything, `apply` saves the affected interfaces as a history entry. `netctl history rollback <id>` puts their link state, MTU and static addresses back.
- `apply` adds addresses and does not remove any. It stops at the first change that fails, reports what was and was not done, and exits non-zero.
- Routes are not saved or restored, and nothing reverts by itself. Keep console access when changing the interface you are connected through.
- Run `netctl doctor` to check the current state for problems before or after applying.

## Backups and profiles

`netctl backup restore <name>` and `netctl profile load <name>` make the saved interfaces match the file, including removing static addresses added since it was saved. Use `--dry-run` to see the changes first. Dynamic and link-local addresses are left alone. Files made by netctl 1.1.1 or earlier contain no addresses, so loading one restores link state and MTU only.

## Watching and scripting

netctl supports JSON output and a watch mode, plus shell completions — useful for wiring `netctl show`/`netctl apply` into GitOps or config-management pipelines instead of hand-running commands.

## Troubleshooting

- **A change is undone later** — netctl changes the running system only. A network service or DHCP client that manages the same interface can overwrite it, and nothing persists across a reboot.
- **Unsure what a config change will do** — use the dry-run preview first.

## Next steps

- [Getting started](getting-started.md)
- [Common workflows](workflows.md)
- [Admin basics](admin-basics.md)

## Operate from the console (UX)

1. Open this route from the nav or command palette and wait for live API data.
2. Use filters/search when present; drill into a row for detail.
3. For mutating actions: confirm role gates and impact before applying.
4. **Empty / fail:** Check service health, auth, and that required CRDs/backends for this domain are installed.
5. **Success:** Live data loads; created/updated objects appear without error toasts.

## Related pages

- [Getting Started](../../getting-started.md)
- [Page index](../../PAGE_INDEX.md)
