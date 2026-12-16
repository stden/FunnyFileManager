# Rust cache maintenance on Unix

Open **F9 → Commands → Space analysis** in a local panel. Press **F5** for
a background scan of allocated blocks on the same filesystem. **Esc** cancels
the scan. For an interactive cleanup, open the target directory or its parent,
type `:cleanup`, and review the unchecked Cargo and sccache rows. Selecting
a row removes eligible files older than 24 hours when you confirm.

## Standalone utility

Build the utility from the repository root with the same compiler as FFM.
The utility shares the file checks with the dialog and uses only the standard
library.

```sh
rustc --edition 2021 --test scripts/ffm-cache.rs -o /tmp/ffm-cache-tests
/tmp/ffm-cache-tests
rustc --edition 2021 -O scripts/ffm-cache.rs -o /tmp/ffm-cache
install -m 755 /tmp/ffm-cache /usr/local/bin/ffm-cache
```

The command takes a cache type, an absolute directory, a budget in MiB and
a minimum age in hours. Run without `--apply` for a preview.

```sh
ffm-cache target /srv/rust_global_target 6144 24
ffm-cache --apply target /srv/rust_global_target 6144 24
ffm-cache sccache /srv/.cache/sccache 2048 24
ffm-cache hermes-ci /root/.hermes/state/git-ci/repos 1024 24
```

- `target` checks the Cargo marker and acquires the profile's existing
  `.cargo-lock` without waiting. The budget applies separately to `debug`
  and `release`. It counts hashed `.rlib` and `.rmeta` files and recognizable
  completed incremental sessions. It leaves executable programs, source files,
  build script outputs with other names, registries, credentials and lock files
  in place. Cargo rebuilds missing intermediates on demand.
- `hermes-ci` checks only `<64 hex digits>/.git/hermes-ci-cache/target` below
  the given repositories directory, with a separate budget for each profile.
- `sccache` checks the sccache signature and the hash and bucket of each
  object. It skips busy files and objects with multiple hard links.

Oldest files go first. Both modification time and recorded access time must
precede the cutoff. On a filesystem mounted with `noatime`, reads may leave
no record. Recent files and busy profiles can temporarily exceed the budget.
The totals cover recognized files in bytes. Use `df` to check the change in
free space, which also depends on allocation, open handles and concurrent writes.

## Hourly timer

[The example service](systemd/ffm-cache.service) uses server-specific paths.
Adjust its commands and `ReadWritePaths` to match the local installation.
Check every path with the preview first. The service uses `--if-present` so a
missing directory does not prevent later checks. The timer checks budgets hourly
with a delay of up to five minutes and catches up after downtime.

```sh
install -m 644 scripts/systemd/ffm-cache.service scripts/systemd/ffm-cache.timer /etc/systemd/system/
systemctl daemon-reload
systemctl enable --now ffm-cache.timer
systemctl list-timers ffm-cache.timer
journalctl -u ffm-cache.service
```

To stop scheduled runs, use `systemctl disable --now ffm-cache.timer`.
