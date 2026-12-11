# Command line

`computy-cli` runs the same engine as the desktop application: checks, reports, preferences,
comparisons and the [MCP server](./mcp). Download it from the
[latest release](https://github.com/ndnci/computy/releases/latest) or build it with
`cargo build --release --manifest-path native/Cargo.toml`.

```sh
computy-cli --help

# Full inventory as JSON
computy-cli --json inventory

# RAM only
computy-cli diagnose --components memory --memory-mib 256 --passes 2

# RAM + storage, with a label
computy-cli diagnose --components memory,storage --label "Before replacement"

# Complete assessment, quick profile
computy-cli --json diagnose --profile quick --label "After replacement"

computy-cli history
computy-cli --json compare BEFORE_ID AFTER_ID
computy-cli export ID --output report.json
computy-cli rename ID "RAM after replacement"
computy-cli settings set --theme system --language en

# Open the installed application at login (optional)
computy-cli startup enable --desktop-path /absolute/path/to/Computy
```

Monitoring, peripherals and tray settings are covered in
[System tray monitoring](./monitoring#cli-and-mcp); cleanup and applications in
[Cleanup, applications and fans](./maintenance).

## Output and exit codes

`Ctrl+C` cancels a diagnostic cleanly. Progress goes to `stderr`; JSON results go to `stdout`.

| Code | Meaning |
| ---: | --- |
| `0` | Completed without a blocking anomaly |
| `1` | Command error |
| `2` | Anomaly detected |
| `3` | No usable checks |
| `130` | Interrupted |

Code `0` may still accompany partial coverage: inspect `summary.status`, `checked/total` and the
individual checks.

## Data directory

Installed CLI and desktop builds use the current user's `com.ndnci.computy` application data
directory. Use `--data-dir PATH` (or `COMPUTY_DATA_DIR`) to isolate history. Development builds
use `.computy` in the repository; pass `--data-dir .computy` to the CLI to share that history.

::: info Containers
A container reports its own runtime environment, not the host's full hardware inventory. Run the
native binary on the computer you want to diagnose. No `--privileged` option is required.
:::
