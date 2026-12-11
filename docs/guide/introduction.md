# What is Computy?

Computy helps you **understand your hardware**: what is inside your computer, whether it
behaves, and how it changes over time. It is a native Rust desktop application, a command line
and an MCP server for AI agents, all sharing the same engine.

Created by [NDNCI](https://www.ndnci.com). No account, no usage tracking: your reports and
preferences stay on your machine.

<Screenshot name="overview" alt="The overview page" />

## What it does

- **Choose checks with independent checkboxes**: RAM, storage, RAM + storage, CPU, or a complete
  assessment, with quick, standard and in-depth profiles. See [Diagnostics](./diagnostics).
- **Read real hardware information**: visible memory, firmware-reported modules and maximum
  capacity, configured transfer rates, form factor and replacement hints, CPU, volumes and
  available sensors.
- **Follow actual progress**, cancel a diagnostic and keep partial results.
- **Keep a history**: a hardware snapshot per report, renaming, JSON export, reruns with the same
  settings and comparison of 2–4 reports.
- **Monitor** RAM, CPU, GPU, volumes and wireless device batteries from the system tray, with the
  top processes and a searchable full list. See [System tray monitoring](./monitoring).
- **Test memory before startup** with an integrated Memtest86+-derived engine, with or without a
  USB drive. See [Preboot memory test](./preboot).
- **Clean up with a mandatory dry run**, manage installed applications and read fan sensors. See
  [Cleanup, applications and fans](./maintenance).
- **Update in place**: an optional daily anonymous check of GitHub releases and a checksum-verified
  install. See [Installation and updates](./installation#in-app-updates).
- **Use it your way**: system, light or dark theme, 25 languages with localized formatting, and
  the same features from the [command line](./cli) or an [MCP agent](./mcp).

::: warning What a result means
An error-free result means no error was observed under the test conditions. It does not certify
fault-free hardware. Computy shows missing information and the scope of each check. Its score out
of 10 summarizes usable checks; it is not a probability of good health.
:::

## A native application

The interface is drawn natively with [GPUI](https://www.gpui.rs/) on the GPU (Vulkan on Linux,
DirectX 11 on Windows, Metal on macOS) and calls the Rust engine in-process: **no web engine, no
Chromium, no WebView.** Any GPU from the last decade, including integrated graphics, is enough;
virtual machines without GPU acceleration fall back to Mesa's software Vulkan driver. The move
from Tauri/WebKit to GPUI is measured in the [resource benchmark](../project/benchmark).

```text
native/     Domain, diagnostics, OS inventory, history, CLI, MCP
desktop/    Native GPUI interface, tray indicators and OS integration
locales/    25 language catalogs keyed by English identifiers
packaging/  Linux package metadata, GRUB entry, icons
```

The domain and diagnostics are independent of the interface. CLI, desktop and MCP share the same
application service. Reports are written atomically with a SHA-256 digest to detect accidental
changes; this digest does not authenticate files against an attacker with the user's permissions.

## Platforms

| Platform | Package | Status |
| --- | --- | --- |
| Linux x86-64 | `.deb` | Validated locally |
| Windows x86-64 | portable `.zip` | Built and tested in CI |
| macOS Intel | `.dmg` | Built and tested in CI |
| macOS Apple Silicon | `.dmg` | Built and tested in CI |

Releases are not signed or notarized yet. See [Validation](../project/validation) for what has
been checked on physical machines.

## Licence

Computy's original code is licensed under the [GNU GPLv3](https://github.com/ndnci/computy/blob/main/LICENSE).
The separately executed preboot component retains GPLv2; bundled dependencies keep their own
licences. See [NOTICE](https://github.com/ndnci/computy/blob/main/NOTICE).
