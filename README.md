# AWF808 Runtime

`awf-runtime` runs the tasks of your [AWF808 Cloud](https://app.awf808.com) agents on
your own computer. It connects out to Cloud over HTTPS, takes the tasks that you
permitted, runs them in isolation using the harness you select and returns the
results. It needs no inbound connection. The AWF808 CLI (`awf`) is optional.

## What you need

- On Linux x64 or arm64, install Git and Bubblewrap. For example, on Ubuntu
  run `sudo apt install git bubblewrap`. The host must permit Bubblewrap to
  create user namespaces.
- On Windows, run all commands **inside a WSL 2 Linux distribution** and install
  the same Linux dependencies there, including the Linux version of Codex.
  WSL 1 is unsupported. The [native Windows preview](#native-windows-preview)
  is limited to diagnostics and sign-in.
- On a Mac with Apple silicon, install the Command Line Tools with
  `xcode-select --install`. Intel Macs are unsupported.
- To use the default harness, use a workspace you administer, the
  [Codex CLI](https://developers.openai.com/codex/cli/) 0.179 or later and
  your own account. Tasks consume your Codex allowance and may incur charges.

## Native Windows preview

The source preview can be installed on a Windows x64 development machine
without WSL. Use Rust 1.90, the MSVC build tools and Windows PowerShell.
From a fresh Runtime source directory, use a private Windows test account.

```powershell
$dir = Join-Path $env:LOCALAPPDATA "AWF808-preview"
cargo install --path . --locked --root $dir
$worker = Join-Path $dir "bin/awf-runtime.exe"
& $worker --version
& $worker check
```

The check is expected to exit unsuccessfully with `enforced: false`.
The preview keeps each attempt's artifacts in memory and offers no shell
commands. Native process isolation and routing to teams that only need
artifacts are still unavailable. Pairing, starting work and installing a
background task are blocked even with `--artifacts-only`. The preview cannot
verify which Runtime home owns a scheduled task, so `service uninstall`
always refuses removal. Use WSL 2 for work.

For a separate sign-in test, use a native `codex.exe` on PATH or set
`AWF_CODEX_PROGRAM` to its absolute path. Run `& $worker login --device-auth`
and `& $worker --json status` with your own test account. Runtime checks that
its folders belong to your Windows user and rejects shared folders.
Uninstall the preview with `cargo uninstall --root $dir awf-runtime`.
The dedicated sign-in folder stays in your user profile.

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

Run `awf-runtime up` for guided setup. Copy your workspace ID from **Execution
Nodes → Connect node**. On a computer reached by SSH, you can also supply the
details directly and sign in through a browser on another device.

```sh
awf-runtime up --workspace WORKSPACE_ID --name laptop --device-auth
```

Check the displayed workspace and machine before approving the code and
selecting permitted teams in the dashboard. Choose background startup or
keep this terminal open. Use `--background` or `--foreground` to specify which.
If the connection drops, run `awf-runtime up` again in the same Runtime home.
It resumes an unexpired request or uses the saved registration. It leaves
a running node alone. A different workspace needs a separate Runtime home.

### Step-by-step setup

For [additional harnesses](#additional-harnesses), check isolation and skip the Codex sign-in.
For Codex, check isolation and Git before signing in. Continue only if `awf-runtime check`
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

## Additional harnesses

Use these optional integrations only with a host that accepts their harness
names. Keep the configuration absent on older hosts. You need a paired
node, working isolation and permission to send the team's task text, inputs
and tool observations to the selected provider. Check the account and cost
first. Each step can consume a new provider request.

### AWF808 Native

Runtime can run the agent loop itself against a local OpenAI-compatible
model server. No vendor CLI or Docker is needed for this option. The server
must list the exact model at `GET /v1/models` and accept non-streaming
`POST /v1/chat/completions` with required function calls. It must return
that model name and one complete function call per response. Use an explicit
loopback IP. Runtime disables redirects and proxy discovery.

In the Runtime home (normally `~/.awf808/runtime`), create a private
`harnesses.json` with mode 0600. Use a JSON array with one entry per
enabled harness. Replace the example model with the server's exact ID.

```json
[
  {"harness":"awf808_native","model":"local-model","endpoint":"http://127.0.0.1:11434/v1"}
]
```

If the server requires bearer authentication, put just its dedicated key in
`awf808_native.key` beside the configuration, also with mode 0600. A local
address does not guarantee local inference. Check the server's data policy.

### Other agent clients

Each client runs in a fresh, non-root Linux container on the node's local
Docker Engine. Install Docker and prepare a trusted local image with the
client on its PATH. Runtime never pulls an image. Use a minimal image with
no account data, pending updates, plugins or additional tools. The client
must work as UID 10001 with a read-only root and a temporary home at
`/tmp`. Check its version in that environment before enabling it. Hermes
also requires `python3` with the `hermes-agent` package installed so
`python3 -I` can import `run_agent`.

Choose a dedicated Docker bridge configured by the operator to allow only
the intended provider endpoints. A bridge name alone does not restrict
egress. Runtime rejects the default bridge and host networking. Use
`none` for an offline test. Do not mount a personal sign-in, workstation,
checkout, Docker socket or Runtime folder into an image.

For example, add the following object to the array to enable Claude Code
after preparing the named local image and restricted network. Replace the
example model, image and network with your own values.

```json
{
  "harness": "claude_code",
  "model": "your-exact-model",
  "image": "local/claude-code:reviewed",
  "network": "claude-egress",
  "key_env": "ANTHROPIC_API_KEY"
}
```

Place a dedicated provider credential in `<harness>.key` beside
`harnesses.json`, for example `claude_code.key`. Use mode 0600 and one
line containing only the key. Keep it out of the image, configuration,
command line and logs. Runtime passes that key only to the chosen client
using the variable named by `key_env`. Docker administrators can inspect
the environment of a running container. Use a trusted, dedicated engine.

| Harness | Configuration name | Client | Credential variable |
| --- | --- | --- | --- |
| Claude Code | `claude_code` | `claude` | `ANTHROPIC_API_KEY` |
| OpenCode | `opencode` | `opencode` | Provider key |
| Antigravity | `antigravity` | `agy` | `GEMINI_API_KEY` |
| GitHub Copilot | `github_copilot` | `copilot` | `COPILOT_GITHUB_TOKEN` |
| Cursor | `cursor` | `cursor-agent` | `CURSOR_API_KEY` |
| Pi | `pi` | `pi` | Provider key |
| Hermes | `hermes` | `hermes` and its Python API | Provider key |
| OpenClaw | `openclaw` | `openclaw` | Provider key |

Use a provider variable accepted by your client, such as
`OPENAI_API_KEY` or `ANTHROPIC_API_KEY`. Specify `provider/model` for
OpenCode and Hermes. Use a model ID such as `gemini-3.1-pro` for
Antigravity. Choose an explicit model on every new harness and leave
reasoning effort empty. One node offers one model per additional harness.

### Check and connect

1. Run `awf-runtime check` and `awf-runtime --json status`. Check the
   isolation report and each configured harness. CLI checks verify the
   local image, credential file, network selection and executable version.
   They do not call the provider to prove account access or model entitlement.
2. Restart the foreground process or run `awf-runtime service restart` after
   a change. To run without Codex, use `awf-runtime --without-codex run`
   or install the service with `awf-runtime --without-codex service install`.
   After a pause, `awf-runtime up` resumes that service without Codex.
3. In Workforce, add or edit an agent. Select the harness and its model
   from an online node with working isolation. Check the allowed teams.
   Use a synthetic task first and inspect the attempt and evidence.

Runtime supplies the authorized context on standard input. Each client
must return one JSON object containing `tool` and `arguments`. Only Runtime
can invoke AWF tools and attach a claim. Invalid responses, client failures
or exhausted limits stop the attempt. A successful program exit alone
cannot close a task. The loop allows up to 64 steps, 2 MiB per request and
512 KiB per response. Each step has 120 seconds for inference, or 300
seconds for OpenClaw to allow for cold starts. The attempt deadline and
lease still apply. No other harness takes over automatically.

## After a restart

Check **Startup** in `awf-runtime status` after installing the service.
On Linux the systemd user service can start at boot if user lingering is
enabled. Check `loginctl show-user "$USER" --property=Linger`. In WSL 2 the
distribution must also be running. A macOS LaunchAgent starts at sign-in
and stops at sign-out. A foreground worker needs a new terminal after reboot.

The worker reconnects with its saved identity. If the workspace still lists
open sessions, Runtime first reports which sessions are still running and
offers no new capacity until the workspace acknowledges that report. Lost
sessions are reconciled by the workspace. Check the task history for the
interrupted attempt and any later attempt. A pending external action may
still need review. Do not resubmit the task just because the computer stopped.

## Pause and resume

Run `awf-runtime down` to stop accepting work. The current sessions can finish.
Use `awf-runtime down --wait` before disconnecting or updating. It returns once
the Runtime has stopped. Use `awf-runtime status` for the local session count.
The dashboard will show the machine offline once its last heartbeat expires.
The pause survives a reboot. Run `awf-runtime up` to resume with the same node
and teams. An installed service starts again unless you specify `--foreground`.

For permanent removal, pause and wait, then **revoke** the node in the
dashboard. Run `awf-runtime remove` for the confirmation command with the
node ID. It checks that Cloud no longer accepts this registration, removes
the service and forgets the registration. It keeps your Codex sign-in and
local records. A future connection needs new approval.

## Apple silicon menu bar

This optional source build uses AppKit and Swift 6. Build the Runtime and
its menu from the same source tree. Use the installed user service for
pause and resume. From the client repository root run:

```sh
cargo build --locked --release
swiftc -swift-version 6 menu/Activity.swift menu/main.swift -o target/release/awf-menu
target/release/awf-runtime up --background
target/release/awf-menu "$PWD/target/release/awf-runtime"
```

Open **AWF** to see the node name, recent connection and active task count.
The menu reads `awf-runtime activity` locally every five seconds. A connection
means a successful workspace exchange within 45 seconds. The dashboard link
opens the matching node on AWF808 Cloud. It stays unavailable for a custom
service address. Pause lets existing tasks finish before Resume becomes
available. **Quit menu only** leaves the service and pairing alone.

To check controls without opening the menu or touching a real service:

```sh
swiftc -swift-version 6 menu/Activity.swift menu/Tests.swift -o target/menu-checks
target/menu-checks
```

## Upgrade and remove

Download the current installer. Run `sh install.sh --check` to see the offered
and installed versions. If you installed through a package manager, use it
for updates. Preserve the same user account and Runtime home.

For a busy node whose **installed** Runtime supports `down --wait`, run
`sh install.sh --drain`. The installer verifies the replacement first, then
asks the old process to stop taking work and waits for its sessions to finish.
Check the task result in the dashboard. Resume with `awf-runtime up --background`
or `awf-runtime up --foreground`. If draining fails, check node status before
retrying. The installer never resumes a paused node by itself.

With an older Runtime, wait for a quiet window and stop the worker first.
Run `sh install.sh` and start it as before. A plain update never signals a
running process. An ordinary failure replacing the executable or notices
restores the previous files. Check `awf-runtime --version` before resuming.
Registration, Codex access and work records stay in place.

To remove an installed node:

1. Revoke it in the dashboard under Execution Nodes. This ends its access at once.
2. Run `sh install.sh --uninstall`. This also removes the service.
3. Delete `~/.awf808/runtime` to delete the sign-in and all local records.

## Solve problems

Run `awf-runtime doctor` to check the background service, the workspace
endpoint, isolation and Codex access. A failed check gives a recovery step
and a nonzero exit status. Repeat after the fix. A foreground-only node can
still run without an installed service. The endpoint probe reads version
metadata without sending credentials. Confirm actual approval in the dashboard.

`awf-runtime logs --limit 20` shows recent attempt timestamps and event types.
It reads the last 256 KiB per local attempt and omits task content, names,
credentials and raw errors. Use `--json` before either command for scripts.
`awf-runtime status` still shows the paired node and configuration.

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
The tests use synthetic services and stand-ins for the model clients. They need working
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
