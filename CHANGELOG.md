# Changes

## 0.1.1

- `awf-runtime up` pairs, checks and starts a computer, and continues an
  interrupted setup. `down` pauses new work and lets current work finish.
  `remove` forgets a registration after it was revoked.
- `awf-runtime doctor` checks readiness. `awf-runtime logs` shows recent
  events without task text, paths or credentials.
- The installer keeps settings and the registration during an update, and
  goes back to the earlier program if the new one does not start.
- A menu for Apple silicon, built from source, shows the state and can pause
  or resume work.
- Nine additional harnesses are available as experiments. Each needs your own
  configuration and an explicit model. Codex stays the default.
- An agent brings its own guidance to a task.
- The source can be built on Windows for diagnostics and sign-in. It does not
  run work there. Use WSL 2.

An existing registration, sign-in and service keep working.

## 0.1.0

First release.
