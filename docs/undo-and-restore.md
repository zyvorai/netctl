# netctl: undo, restore and limits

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
