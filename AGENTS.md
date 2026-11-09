# Agent Instructions

## Project Records

- Before starting work, read the applicable records in `docs/agent-records/`.
- Treat these records as project-specific operational constraints and lessons
  learned from prior development work.
- For any release, packaging, Scoop, or upstream-sync task, read
  `docs/agent-records/fork-release.md`.

## Test Isolation

- Never run psmux tests or commands that may create sessions in the default
  namespace when working from an active psmux session.
- Some Rust tests create sessions internally and bypass the CLI `-L` option.
  Do not run `cargo test --all-targets` locally unless the process is inside a
  disposable Windows account, VM, or CI environment.
- Prefer safe targeted unit tests that do not start psmux servers, together
  with `cargo check`.
- Run runtime and integration checks with a unique namespace:
  `psmux -L <unique-test-namespace> ...`.
- See `docs/agent-records/runtime-test-isolation.md` for the warm-server reason
  that `-L` is required when testing a newly built binary.
- Snapshot the default session list before and after runtime checks. Stop and
  investigate if it changes.
- Clean up only the test namespace with
  `psmux -L <unique-test-namespace> kill-server`.
- Never use bare `psmux kill-server` for test cleanup: it is scoped to the
  DEFAULT namespace (#649), so it misses your test namespace and hits whatever
  the user is running in the default one. Never use `kill-server -a` either,
  which is the deliberate every-namespace sweep.
- Run the full test suite only in CI or another disposable Windows environment
  where user sessions cannot be affected.
