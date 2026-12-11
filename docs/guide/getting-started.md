# Getting started

## Download

Every [GitHub release](https://github.com/ndnci/computy/releases/latest) carries the desktop
application and the command line for each platform, with a SHA-256 manifest per platform.

| Platform | Desktop application | Command line |
| --- | --- | --- |
| Linux x86-64 (Debian, Ubuntu…) | `Computy_<version>_amd64.deb` | `computy-cli_<version>_linux-x86_64.tar.gz` |
| Windows x86-64 | `Computy_<version>_windows-x86_64.zip` | `computy-cli_<version>_windows-x86_64.tar.gz` |
| macOS Apple Silicon | `Computy_<version>_macos-aarch64.dmg` | `computy-cli_<version>_macos-aarch64.tar.gz` |
| macOS Intel | `Computy_<version>_macos-x86_64.dmg` | `computy-cli_<version>_macos-x86_64.tar.gz` |

### Linux

```sh
sudo apt install ./Computy_<version>_amd64.deb
```

Computy then appears in the applications menu. The package recommends `mesa-vulkan-drivers` for
machines without a hardware Vulkan driver, and installs the preboot helper with its GPL sources.

### Windows

Extract the zip and run `computy.exe`. The build is portable: nothing is installed system-wide.

### macOS

Open the disk image and drag Computy to Applications. Releases are not notarized yet: the first
launch needs **right-click → Open**.

## Your first diagnostic

1. Open **Diagnostics**.
2. Tick the components to check — RAM, storage, CPU — and choose the **quick** profile.
3. Start the diagnostic. Progress is real and the diagnostic can be cancelled at any time;
   partial results are kept.

<Screenshot name="diagnostics" alt="Choosing the checks of a diagnostic" />

The report is saved automatically in **History**. Open it to see every check, its measurements and
its limits, then rerun it later with the same settings to compare.

## From the terminal

```sh
tar -xzf computy-cli_<version>_linux-x86_64.tar.gz
./computy-cli diagnose --profile quick --components memory,storage
```

See [Command line](./cli) for every command and [AI agents (MCP)](./mcp) to give an agent access.

## Updating

Enable **Preferences → Updates** to check GitHub releases once a day; Computy downloads the
installer for your platform, verifies its checksum and installs it. Details and the manual path
are in [Installation and updates](./installation).
