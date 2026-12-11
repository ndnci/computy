<p align="center">
  <img src="desktop/assets/brand/logo-300.png" alt="Computy" width="120">
</p>

<h1 align="center">Computy</h1>

<p align="center">
  <strong>Understand your hardware.</strong><br>
  A native desktop application, command line and MCP server to inspect, test and track your
  computer — no account, no usage tracking, your history stays on your machine.
</p>

<p align="center">
  <a href="https://github.com/ndnci/computy/actions/workflows/checks.yml"><img src="https://github.com/ndnci/computy/actions/workflows/checks.yml/badge.svg" alt="CI"></a>
  <a href="https://github.com/ndnci/computy/releases"><img src="https://img.shields.io/github/v/release/ndnci/computy?include_prereleases&amp;color=234d3c&amp;label=release" alt="Latest release"></a>
  <a href="https://ndnci.github.io/computy/"><img src="https://img.shields.io/badge/docs-ndnci.github.io%2Fcomputy-234d3c" alt="Documentation"></a>
  <a href="https://ndnci.github.io/computy/guide/introduction#platforms"><img src="https://img.shields.io/badge/platforms-Linux%20%C2%B7%20Windows%20%C2%B7%20macOS-234d3c" alt="Linux, Windows and macOS"></a>
  <a href="https://ndnci.github.io/computy/guide/mcp"><img src="https://img.shields.io/badge/MCP-server-234d3c" alt="MCP server"></a>
  <a href="LICENSE"><img src="https://img.shields.io/badge/licence-GPL--3.0-234d3c" alt="Licence: GPL-3.0"></a>
</p>

<p align="center">
  <a href="docs/public/screenshots/presentation.png"><img src="docs/public/screenshots/presentation.png" alt="Computy in light and dark mode" width="100%"></a>
</p>

---

Computy tells you what is inside your computer, whether it behaves, and how it changes over time.
It reads the hardware the operating system and firmware expose, runs bounded checks on memory,
storage and processor, keeps every report with a hardware snapshot, and watches usage from the
system tray. The same Rust engine serves the desktop application, the command line and AI agents
over MCP. Missing information stays missing: nothing is turned into a fake success.

## Quick start

Download the package for your platform from the
[latest release](https://github.com/ndnci/computy/releases/latest):

| Platform | Desktop application | Command line |
| --- | --- | --- |
| Linux x86-64 | `Computy_<version>_amd64.deb` | `computy-cli_<version>_linux-x86_64.tar.gz` |
| Windows x86-64 | `Computy_<version>_windows-x86_64.zip` (portable) | `computy-cli_<version>_windows-x86_64.tar.gz` |
| macOS Apple Silicon | `Computy_<version>_macos-aarch64.dmg` | `computy-cli_<version>_macos-aarch64.tar.gz` |
| macOS Intel | `Computy_<version>_macos-x86_64.dmg` | `computy-cli_<version>_macos-x86_64.tar.gz` |

```sh
sudo apt install ./Computy_<version>_amd64.deb      # Debian, Ubuntu…

computy-cli diagnose --profile quick --components memory,storage
computy-cli history
computy-cli --json compare BEFORE_ID AFTER_ID
computy-cli mcp                                      # read-only MCP server over stdio
```

Open **Diagnostics**, tick the components, choose the quick profile and start: the report is
saved in **History**. See [Getting started](https://ndnci.github.io/computy/guide/getting-started).

## Features

- **Honest diagnostics** — RAM patterns and inversions, SMART/NVMe telemetry, a synchronized file
  round trip and CPU known-answer checks, with quick, standard and in-depth profiles. Real
  progress, cancellation and partial results. [Methodology](https://ndnci.github.io/computy/guide/diagnostics)
- **Real hardware information** — memory modules and maximum capacity reported by the firmware,
  transfer rates, form factor and replacement hints, CPU, volumes and sensors.
- **History and comparison** — a hardware snapshot per report, renaming, JSON export, reruns with
  the same settings and side-by-side comparison of 2–4 reports.
- **Preboot memory test** — an integrated Memtest86+-derived engine, with or without a USB drive,
  with explicit consent at every step. [Details](https://ndnci.github.io/computy/guide/preboot)
- **System tray monitoring** — RAM, CPU, GPU, volumes and wireless device batteries, the top
  processes and a searchable full list. [Details](https://ndnci.github.io/computy/guide/monitoring)
- **Cleanup with a mandatory dry run** — AND/OR/NOT filters, unused Docker objects, bounded
  recurring cleanup, installed applications and fan sensors. [Details](https://ndnci.github.io/computy/guide/maintenance)
- **CLI and MCP** — the same checks, reports and preferences from the terminal or an AI agent,
  read-only by default. [CLI](https://ndnci.github.io/computy/guide/cli) · [MCP](https://ndnci.github.io/computy/guide/mcp)
- **Native and light** — Rust and [GPUI](https://www.gpui.rs/), drawn on the GPU: no web engine,
  no WebView. System, light or dark theme; 25 languages. In-app updates, checksum-verified.

> [!IMPORTANT]
> An error-free result means no error was observed under the test conditions. It does not
> certify fault-free hardware. The score out of 10 summarizes usable checks; it is not a
> probability of good health.

## Screenshots

Screenshots are taken by GitHub Actions from the current code, on a fictional demo machine. They
follow your GitHub theme (light or dark); click one to open it full size.

<table>
  <tr>
    <td width="50%"><a href="docs/public/screenshots/diagnostics-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/diagnostics-dark.png"><img src="docs/public/screenshots/diagnostics-light.png" alt="Choosing a diagnostic"></picture></a><p align="center"><sub><b>Choosing a diagnostic</b> · <a href="docs/public/screenshots/diagnostics-light.png">light</a> · <a href="docs/public/screenshots/diagnostics-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="docs/public/screenshots/result-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/result-dark.png"><img src="docs/public/screenshots/result-light.png" alt="Diagnostic results"></picture></a><p align="center"><sub><b>Diagnostic results</b> · <a href="docs/public/screenshots/result-light.png">light</a> · <a href="docs/public/screenshots/result-dark.png">dark</a></sub></p></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/public/screenshots/compare-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/compare-dark.png"><img src="docs/public/screenshots/compare-light.png" alt="Comparing reports"></picture></a><p align="center"><sub><b>Comparing reports</b> · <a href="docs/public/screenshots/compare-light.png">light</a> · <a href="docs/public/screenshots/compare-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="docs/public/screenshots/memory-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/memory-dark.png"><img src="docs/public/screenshots/memory-light.png" alt="Memory"></picture></a><p align="center"><sub><b>Memory</b> · <a href="docs/public/screenshots/memory-light.png">light</a> · <a href="docs/public/screenshots/memory-dark.png">dark</a></sub></p></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/public/screenshots/processes-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/processes-dark.png"><img src="docs/public/screenshots/processes-light.png" alt="Processes"></picture></a><p align="center"><sub><b>Processes</b> · <a href="docs/public/screenshots/processes-light.png">light</a> · <a href="docs/public/screenshots/processes-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="docs/public/screenshots/clean-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/clean-dark.png"><img src="docs/public/screenshots/clean-light.png" alt="Cleanup preview"></picture></a><p align="center"><sub><b>Cleanup preview</b> · <a href="docs/public/screenshots/clean-light.png">light</a> · <a href="docs/public/screenshots/clean-dark.png">dark</a></sub></p></td>
  </tr>
  <tr>
    <td width="50%"><a href="docs/public/screenshots/applications-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/applications-dark.png"><img src="docs/public/screenshots/applications-light.png" alt="Applications"></picture></a><p align="center"><sub><b>Applications</b> · <a href="docs/public/screenshots/applications-light.png">light</a> · <a href="docs/public/screenshots/applications-dark.png">dark</a></sub></p></td>
    <td width="50%"><a href="docs/public/screenshots/settings-light.png"><picture><source media="(prefers-color-scheme: dark)" srcset="docs/public/screenshots/settings-dark.png"><img src="docs/public/screenshots/settings-light.png" alt="Preferences"></picture></a><p align="center"><sub><b>Preferences</b> · <a href="docs/public/screenshots/settings-light.png">light</a> · <a href="docs/public/screenshots/settings-dark.png">dark</a></sub></p></td>
  </tr>
</table>

More in the [desktop application tour](https://ndnci.github.io/computy/guide/desktop).

## Documentation

The full documentation is at **[ndnci.github.io/computy](https://ndnci.github.io/computy/)**:

- [What is Computy?](https://ndnci.github.io/computy/guide/introduction) · [Getting started](https://ndnci.github.io/computy/guide/getting-started) · [Installation and updates](https://ndnci.github.io/computy/guide/installation)
- [Diagnostics](https://ndnci.github.io/computy/guide/diagnostics) · [Preboot memory test](https://ndnci.github.io/computy/guide/preboot) · [Monitoring](https://ndnci.github.io/computy/guide/monitoring) · [Cleanup and applications](https://ndnci.github.io/computy/guide/maintenance)
- [Command line](https://ndnci.github.io/computy/guide/cli) · [AI agents (MCP)](https://ndnci.github.io/computy/guide/mcp) · [Security and agent access](https://ndnci.github.io/computy/reference/security)
- [Developer guide](https://ndnci.github.io/computy/contributing/development) · [Validation](https://ndnci.github.io/computy/project/validation) · [Changelog](CHANGELOG.md)

## Building from source

Docker provides Rust and the GPUI system libraries; no compiler is needed on the host.

```sh
git clone https://github.com/ndnci/computy.git && cd computy
npm ci
npm run desktop                  # desktop/target/release/computy
npm run package                  # Linux .deb in release/
docker compose run --build --rm verify   # engine, desktop and catalog checks
```

See the [developer guide](https://ndnci.github.io/computy/contributing/development) for host builds, tests, CI and releases.

## Licence

Computy's original code is licensed under the [GNU GPLv3](LICENSE). The separately executed
preboot component retains GPLv2; bundled dependencies keep their own licences. See
[NOTICE](NOTICE).

Created by **[NDNCI](https://www.ndnci.com)**.
