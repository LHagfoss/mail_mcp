
## Terminal access

Install with `cargo install --locked --path . --bin mailctl`. Run `mailctl accounts list`, then `mailctl list-folders` and `mailctl list-emails --limit 5`. Keep the same `--account` and `--folder` when using a UID with `mailctl read-email --uid 123`. Run each command with `--help` for flags.

The CLI uses the same account configuration and write restrictions as the server. Sending requires `--confirm-send`, flags require `--confirm-change`, and moves including Trash require `--confirm-move`. Message bodies supplied as arguments can appear in shell history and process listings.
