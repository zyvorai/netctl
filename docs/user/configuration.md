# Configuration

netctl's config surface is the file you pass to `apply` — a YAML or TOML list of interfaces, each with a state, an MTU and addresses.

## Config file format

```bash
sudo netctl apply config/network-config.example.yaml
```

The example file in the repo (`config/network-config.example.yaml`) is the starting point — copy and edit it for your host's interfaces. TOML is also accepted.

## Safety around `apply`

- `apply` supports a dry-run mode so you can preview the diff before it touches the running network state.
- `apply` does not take a backup. Run `netctl backup create <name>` first. A restore brings back link state and MTU, not addresses.
- Run `netctl doctor` to check the current state for problems before or after applying.

## Watching and scripting

netctl supports JSON output and a watch mode, plus shell completions — useful for wiring `netctl show`/`netctl apply` into GitOps or config-management pipelines instead of hand-running commands.

## Troubleshooting

- **`apply` reports a conflict with systemd-networkd** — netctl integrates with systemd-networkd/resolved rather than owning the link exclusively; check for a competing `.network` file.
- **Unsure what a config change will do** — use the dry-run preview first, and note the current addresses (`netctl show`) before you change them.

## Next steps

- [Getting started](getting-started.md)
- [Common workflows](workflows.md)
- [Admin basics](admin-basics.md)

