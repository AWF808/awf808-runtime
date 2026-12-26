# AWF808 Runtime

`awf-runtime` runs the tasks of your [AWF808 Cloud](https://app.awf808.com) agents on
your own computer. It connects out to Cloud over HTTPS, takes the tasks that you
permitted, runs them in isolation with your own Codex account and returns the
results. It needs no inbound connection. The AWF808 CLI (`awf`) is optional.

## What you need

- On Linux x64 or arm64, install Git and Bubblewrap. For example, on Ubuntu
  run `sudo apt install git bubblewrap`. The host must permit Bubblewrap to
  create user namespaces.
- On Windows, run all commands **inside a WSL 2 Linux distribution** and install
  the same Linux dependencies there, including the Linux version of Codex.
  WSL 1 and native Windows are unsupported.
- On a Mac with Apple silicon, install the Command Line Tools with
  `xcode-select --install`. Intel Macs are unsupported.
- To run tasks, use a workspace you administer, the
  [Codex CLI](https://developers.openai.com/codex/cli/) 0.179 or later and
  your own account. Tasks consume your Codex allowance and may incur charges.

## Install and connect

**The Mac program is a Terminal beta.** It has no Developer ID signature, and
Apple has not notarized it. The installer compares it with a checksum. That
shows that the download is complete, and it does not prove who made it.
Install it only if you accept this. Leave the protections of macOS as they are.

On Linux, inside WSL 2 or in Terminal on a Mac, run these commands in a new folder.

```sh
curl -fsSLO https://app.awf808.com/download/awf-runtime/install.sh
sh install.sh
export PATH="$HOME/.local/bin:$PATH"
```

Check isolation and Git before signing in. Continue only if `awf-runtime check`
shows `"enforced": true` and Codex reports version 0.179 or later.

```sh
awf-runtime check
codex --version
awf-runtime login
```

`awf-runtime login` opens the sign-in of Codex. It uses a folder of its own, so your
personal Codex settings stay apart. The credential stays on this computer.

In the dashboard open **Execution Nodes → Connect node**. Copy the command that it
shows and run it here:

```sh
awf-runtime pair --workspace WORKSPACE_ID --name laptop
```

Compare the workspace, node and machine with the dashboard. Choose the teams
that may use this computer and enter the code there within ten minutes. It
works once. Wait for `Paired` before continuing. On restart the node uses its
saved registration.

Keep the node running in a terminal with `awf-runtime run`. For automatic
startup at sign-in, use the background service instead. On Linux, including
WSL 2, first check that `systemctl --user show --property=Version` works.
If the user service manager is unavailable, keep using the terminal.

```sh
awf-runtime service install
awf-runtime status
```

On Linux run `loginctl enable-linger` once if the service should also run while
you are signed out. The computer and, on Windows, WSL 2 must stay running.

## What it can reach

Task commands run in a separate folder with a fixed search path and no
network access. `awf-runtime check` tests restrictions on files, credentials
and connections. A failed check stops the node from running work. The agent
acts through Runtime tools and Cloud checks your permission for each operation.
Task text, team instructions and file contents go to your model provider.

## Upgrade and remove

Download and run the installer again. When no task is running, use
`awf-runtime service restart` or restart the foreground process. The
registration and sign-in stay. To remove an installed node:

1. Revoke it in the dashboard under Execution Nodes. This ends its access at once.
2. Run `sh install.sh --uninstall`. This also removes the service.
3. Delete `~/.awf808/runtime` to delete the sign-in and all local records.

## Solve problems

Start with `awf-runtime status`.

| What you see | What to do |
| --- | --- |
| Codex: not ready | Run `awf-runtime login`. Check that `codex --version` is 0.179 or later. |
| Isolation: not ready | Run `awf-runtime check`. On Linux check Git, Bubblewrap and user namespaces. On macOS install the Command Line Tools. |
| The pairing request is expired | Run `pair` again. A code lasts ten minutes. |
| This node was withdrawn | Someone revoked it. Pair it again with `--replace` if you still may. |
| Another Runtime already uses ... | It already runs. Stop it with `awf-runtime service uninstall`, or set another `AWF_RUNTIME_HOME`. |
| waiting for AWF808 | The connection is down. The node tries again by itself. |

The service writes `~/.awf808/runtime/runtime.log` on macOS. On Linux use
`journalctl --user -u awf808-runtime`. Private records of each attempt are in
`~/.awf808/runtime/diagnostics` for 14 days. They can contain task text.

## Settings

| Variable | Meaning |
| --- | --- |
| `AWF_RUNTIME_HOME` | Folder for the registration, scratch space and records. Default `~/.awf808/runtime` |
| `AWF_NODE_CAPACITY` | Tasks at the same time. Default 2 |
| `AWF_ATTEMPT_MINUTES` | Longest time for one attempt. Default 60 |
| `AWF_CODEX_PROGRAM` | Absolute path of Codex if it is missing from `PATH` |
| `AWF_CODEX_ACCOUNT` | Require this ChatGPT account before any task is sent |
| `AWF_SANDBOX_READ` | More folders that commands may read. Every task can read them |

The service remembers your Codex program and the absolute directories in
`PATH` at installation. Run `awf-runtime service install` again after changing
your settings, moving Codex or switching Node.js versions.

## Versions

| Runtime | AWF808 Cloud interface | Codex CLI |
| --- | --- | --- |
| 0.1 | 1.x | 0.179 or later |

Cloud adds to interface 1 without breaking it. A node with a version that Cloud no
longer accepts gets no work and says so.

## Build from source

Install Rust 1.90.0, Python 3, a C linker and the platform dependencies above.
The tests use a synthetic service and Codex stand-in. They need working
isolation and never call a model or require an account.

```sh
cargo test --locked
cargo build --locked --release
export PATH="$PWD/target/release:$PATH"
awf-runtime check
```

## Report an issue

Use the Issues tab of the AWF808 Runtime repository. Include your OS, processor,
`awf-runtime --version`, `codex --version`, a small example and the expected
result. Omit pairing codes, credentials, personal details, logs and workspace
data. We regenerate this repository from reviewed source at each release.
`src/client/` comes from the node operations in the service interface.
We are deferring outside pull requests.

## License

Copyright 2026 808 Atoms LLC. Licensed under the [Apache License, Version 2.0](LICENSE).
See [NOTICE](NOTICE) and [THIRD-PARTY-NOTICES.txt](THIRD-PARTY-NOTICES.txt). The license
covers this program. It grants no access to AWF808 Cloud and no right to its name.
