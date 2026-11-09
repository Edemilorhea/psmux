# Fork release (tcmux)

The owner ships this fork to their own machines as the Scoop package `tcmux`.
Upstream does not receive these builds. Read this file before any release or
upstream sync.

## Where things live

| Item | Location |
|---|---|
| Fork source | `Edemilorhea/psmux`, branch `selfdev` (git remote `fork`) |
| Upstream | `psmux/psmux` (git remote `origin`) |
| Release zip | GitHub Release `v<Version>` on `Edemilorhea/psmux` |
| Scoop manifest | `bucket/tcmux.json` in `Edemilorhea/scoop-bucket` (local clone `E:/tools/scoop-bucket`) |
| Build scripts | `scripts/pack-fork.ps1` (zip), `scripts/release-fork.ps1` (whole flow) |

The bucket holds manifests only. Binaries live only in the Release.

## Naming

- Scoop package, shim command, Start menu entry: `tcmux`.
- `bin` maps `psmux.exe` to the shim `tcmux` only. There are no `pmux` or
  `tmux` shims, so it never collides with the official `psmux` package or with
  `~/.cargo/bin`.
- Version: `<upstream version>-fork.<N>`, for example `3.4.0-fork.2`. Reset `N`
  to 1 when the upstream version changes. Tag: `v<Version>`.
- Zip: `psmux-fork-<Version>-x64.zip`.

## Zip layout

```
psmux.exe  pmux.exe  tmux.exe
conpty/conpty.dll  conpty/OpenConsole.exe
```

The `conpty/` files come from the NuGet package
`Microsoft.Windows.Console.ConPTY` (default `-ConptyVersion` in
`pack-fork.ps1`; x64 only). psmux loads `<exe dir>/conpty/` by itself.
`PSMUX_CONPTY_DIR` overrides it: a path loads that folder, and `off` forces the
inbox ConPTY. The bundled DLL does not update itself. Check for a newer NuGet
version at each release and change the default `-ConptyVersion` if needed.

## Release steps

1. Commit all work on `selfdev`. Tracked files must be clean.
2. Run:

   ```
   pwsh -NoProfile -File scripts/release-fork.ps1 -Version 3.4.0-fork.2
   ```

   The script stops before publishing if any of these fail: version format,
   branch is not `selfdev`, uncommitted tracked changes (repo or bucket), tag
   already on `fork`. Then it:

   1. pushes `selfdev` to `fork`;
   2. runs `cargo build --release`;
   3. runs `pack-fork.ps1`;
   4. creates the GitHub Release with `--repo Edemilorhea/psmux`;
   5. compares the uploaded digest with the local SHA256, and stops before the
      manifest step if they differ;
   6. rewrites `version`, `url`, `hash` in `bucket/tcmux.json`, then commits and
      pushes the bucket.

3. On each machine: `scoop update; scoop update tcmux`.

The manifest has no `checkver` or `autoupdate`. Scoop sees a new version only
after step 6.

Publishing creates a public release and pushes to two repositories. Run the
script only when the owner asks for a release. The script never touches
`origin`.

## Monthly upstream sync

1. `git fetch origin`.
2. Rebase or merge `origin/master` into `selfdev`. Resolve conflicts. Expect
   conflicts in `docs/diagnostics.md` (the fork paragraph about the bundled
   ConPTY) and `crates/portable-pty-psmux/src/win/psuedocon.rs`
   (`bundled_conpty_dir`, the `off` switch).
3. `cargo check`. Do not run `cargo test --all-targets` (see
   `runtime-test-isolation.md`).
4. Release with the steps above. Use the new upstream version in `-Version`.

## Install and update on a machine

```
scoop bucket add edemilorhea https://github.com/Edemilorhea/scoop-bucket
scoop install edemilorhea/tcmux
```

Installing into `~/scoop/apps/tcmux/` does not disturb a running psmux.
Replacing `~/.cargo/bin/*.exe` does: stop psmux first. A bare `kill-server`
ends only the default namespace; `kill-server -a` ends all namespaces.

If `PSMUX_CONPTY_DIR` is set in the environment, it wins over the bundled
ConPTY. A shell started before the variable was removed keeps the old value.
