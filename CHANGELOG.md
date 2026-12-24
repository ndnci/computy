# Changelog

Notable user-facing changes are recorded here in English, newest first, following
[Keep a Changelog](https://keepachangelog.com/en/1.1.0/). Versions use
[Semantic Versioning](https://semver.org/spec/v2.0.0.html); `0.x` releases remain
under active development. Earlier entries were reconstructed from repository
commits and locally built packages, not from previously published store releases.

## [Unreleased]

### Added

- Documentation site at <https://ndnci.github.io/computy/>: getting started,
  a tour of the desktop application, diagnostics methodology, preboot test,
  monitoring, cleanup, command line, MCP, security and the developer guide.
- README and documentation screenshots are now taken by GitHub Actions from the
  current code, in English, light and dark, on a fictional demo machine, and
  refreshed whenever the interface or its translations change. Pull requests
  that change the interface show the affected screens before and after, with a
  pixel difference.

### Changed

- The README follows the layout of the other NDNCI projects: badges, a light/dark
  presentation image and screenshots that follow the GitHub theme, with the
  details moved to the documentation site.
- Documentation-only changes no longer start the four-platform build.
- The engine, command line, MCP server and new reports write English text.
  The interface still shows it in the selected language, and reports saved by
  earlier versions keep displaying as before.

### Fixed

- Every translation was reviewed against the original French. The catalogs
  had been machine-translated and were often wrong or meaningless: "DEINE
  ANTWORTUNGEN" in German, "Hakkında About About About" in Turkish, the CPU
  called a "crime prevention unit" in Arabic, Secure Boot a "safety boot" in
  Chinese, and in several languages sentences that said the opposite of the
  original. More than half of the entries of each language were rewritten,
  lost placeholders were restored, and units read GiB and MiB everywhere.
- About sixty engine messages were shown in French whatever the language:
  errors, preferences, report comparison and the Windows memory diagnostic.
  They are now translated in every language, like the "Removable" disk label
  and the "Report 2" column badge of the comparison.
- English text garbled by machine translation: the comparison and overview
  headings, the thorough diagnostic badge, an About sentence and the diagnostic
  texts, such as "Byte-by-byte byte byte byte", "Writing Reasons" or "CCC
  meters".
- The Linux launcher entry and package description are in English, with the
  French launcher description kept as a translation.
- French left in every language: "64 Mio · 1 passe" and "512 Mio · 4 passes"
  on the diagnostic profiles, "Source : …" above the memory modules, the space
  before the colon of the history results count and of the verified pre-boot
  destination, and the engine error for an inaccessible test folder. A single
  pass now reads "1 pass", and the memory page says "No module identified by
  the firmware." instead of "None module(s)".
- The memory module part number was called "Reference", and in Japanese,
  Korean, Russian, Ukrainian and Chinese "Baseline". It now reads "Part
  number" in every language, the comparison row reads "Module part numbers",
  and the badge of the first report reads "Reference report".
- The notice about unreadable history files reads correctly in every language
  whatever the number of files, instead of "file(s)" or a plural that was wrong
  for a single file in Polish and other languages.
- The descriptions of the two additional storage checks wrap instead of being
  cut off at the edge of their card.
- Temperatures, memory speeds in the comparison and the number of verified
  processor calculations used French number formatting (a decimal comma) in
  every language.
- On macOS, starting at login opened the Computy window instead of showing only
  the enabled indicators. The login item created by version 0.4.0 is removed at
  the first launch, so that Computy does not start twice; macOS may ask you to
  allow Computy to control System Events for that.

## [0.4.0] - 2026-11-17

### Added

- Preferences → **Updates**: Computy checks the releases published on GitHub
  once a day (an anonymous request, its only network connection; it can be
  turned off), shows the new version and its notes, and **Update to …**
  downloads the installer, verifies its published SHA-256 and installs it. On
  Linux the package is installed with the system password prompt and Computy
  restarts; on Windows the portable executable is replaced; on macOS the disk
  image opens. A dot on **Preferences** signals an available update. The CLI
  adds `update` and `settings set --update-check`.
- Preferences → **Wireless device batteries**, disabled by default: one system
  tray indicator per selected mouse, keyboard, headset or other wireless
  peripheral, using the same tray style as the metric indicators. The device
  type and its icon are detected automatically and can be changed per device.
  A disconnected device's indicator is hidden and returns on reconnection.
  Devices that only report a coarse level (Low, Normal, Full) show that level
  instead of an invented percentage. Clicking an indicator lists every
  connected wireless device. Values are read from the system (UPower and BlueZ
  on Linux, Bluetooth device properties on Windows, the Bluetooth profile on
  macOS) without contacting the device. The CLI adds `peripherals` and
  `settings set --battery-enabled/--battery-devices`; MCP adds the read-only
  `computy_peripherals` tool.

### Fixed

- Garbled percentages and labels in several languages: Japanese showed
  "ツイート" (tweet) instead of "%" and as the "Quit Computy" label, Arabic,
  Bengali, Chinese, Hebrew, Korean, Swahili, Turkish, Ukrainian, Urdu and
  Vietnamese showed broken percent signs or machine-translation artifacts.
  A catalog test now rejects such artifacts.
- The desktop application builds on Windows again: embedded icon and artwork
  paths are now escaped correctly in the generated asset table.
- Documentation screenshots and benchmark results no longer show the host name
  or home-directory path of the machine they were recorded on. Screenshot
  fixtures and benchmarks are now anonymised when recorded, and a privacy check
  (`npm run check:privacy`, also run in CI and as an optional pre-commit hook)
  rejects such details in tracked files.

## [0.3.1] - 2026-11-16

### Added

- Preferences → System tray monitor: **Keep running in the background when
  closed**, enabled by default. Closing the window then leaves Computy and its
  indicators running; turning it off makes the close button quit. The CLI
  (`settings set --keep-running-on-close`) and MCP preferences accept the same
  setting.

### Changed

- Translation catalogs are now one file per language in `locales/`, keyed by
  semantic English identifiers (`settings.save_preferences`) instead of the
  French sentences. Engine messages and reports saved by earlier versions are
  still translated through the French catalog. 79 unused messages and 33
  entries identical in every language (product names, units) were removed.

### Fixed

- On Linux, closing the main window (or the tray popover while the window was
  closed) quit Computy and removed its tray indicators. GPUI is now patched
  (`vendor/gpui`) so the application only quits explicitly.

## [0.3.0] - 2026-11-16

### Changed

- The desktop interface is now native Rust drawn on the GPU with GPUI, instead
  of a Tauri window rendering React in the system web engine. Pages, themes,
  languages, the tray indicators and their popover keep the same layout and
  behavior; a frozen-data pixel comparison against 0.2.0 is described in
  `docs/VALIDATION.md`.
- Much lower resource use, measured on the same machine
  (`docs/BENCHMARK.md`): 53 MiB instead of 219 MiB in the
  background, 79 MiB instead of 277 MiB with the window open, one process and
  30 threads instead of seven processes and about 120 threads, and roughly half
  the CPU time.
- Starting in the background creates no window at all; closing the window frees
  the interface while monitoring continues in the tray.
- On Linux the window draws its own title bar with minimize, maximize and close
  buttons; closing keeps Computy running in the tray.
- Process icons are decoded as small thumbnails, and only the visible rows of
  the process list are drawn.
- Arabic, Hebrew, Persian and Urdu text keeps a left-to-right page layout.

### Removed

- WebKitGTK, GTK, WebView2/WKWebView and the bundled web frontend. The Linux
  package now depends on Vulkan (`libvulkan1`), with Mesa's software driver
  recommended for machines without a hardware driver.
- The Linux AppImage and the Windows NSIS installer; Windows builds are
  published as a portable zip. Windows and macOS builds are compiled by CI but
  have not been physically tested with the new interface.

## [0.2.0] - 2026-10-29

### Added

- Cleanup workspace and native CLI with a mandatory persisted dry run, reviewed
  selection, logical-byte totals, and explicit confirmation before deletion.
- Nested AND/OR/NOT conditions for paths/regex, names, extensions, content MIME,
  size, age and creation/modification dates; included/excluded directories and
  a project `node_modules` mode.
- Opt-in local Docker image/stopped-container/unused-volume inspection and exact
  object removal, without blanket prune commands or automated volume deletion.
- File cleanup automations created from reviewed previews, with fresh scans,
  per-run byte limits, missed-run handling and retained last results.
- Searchable installed-application inventory, launch/reveal actions, manager
  removal previews and confirmed uninstall. Flatpak/Snap can optionally remove
  package-managed data; unsupported data ownership remains explicit.
- Read-only fan RPM/PWM capabilities where the OS exposes them, plus application
  and fan inventory tools for MCP. Unvalidated manual fan controls stay disabled.

### Changed

- Indicators at login are enabled by default for installed builds. Explicit
  opt-outs persist; background launches keep the main window hidden.
- Removed repeated privacy slogans and the normal Rust-engine connection badge.
  Connection errors and loading feedback remain actionable.
- New maintenance pages use the existing themes and 25-language interface.

### Fixed

- Cleanup exclusions and protected application data use the same canonical
  path form as scan roots, including Windows verbatim paths and future folders.
- White corners around the tray popover by making its native surface transparent.
- Linux menu summary follows the selected system-bar style; the detailed
  popover keeps its percentage ring independently.
- Sidebar scrolling uses a separate compositing layer and a stable scrollbar gutter.


## [0.1.6] - 2026-10-29

### Fixed

- CPU/RAM indicators disappearing after GNOME rediscovers a shared D-Bus service.
  Every indicator now has a persistent independent service identity, and missing
  registrations are recovered even when the watcher keeps the same bus owner.
- Missing spacing between Save preferences and Installation and data.

### Changed

- Login startup now uses `--background`: enabled indicators appear without the
  main window. Manual launches reopen the existing window; duplicate background
  launches do not raise it. A background launch with no enabled indicators exits.
- Startup settings explicitly describe monitoring at login in all 25 languages.
  Startup remains opt-in, and existing legacy startup arguments stay supported.

## [0.1.5] - 2026-10-29

### Added

- An explicit Quit Computy action in the main application and a GTK `app.quit`
  action for GNOME's dock, separate from hiding the window.
- Confirmed uninstall and data-erasure controls in Preferences, including portable
  installation guidance. History, preferences and pending imports can be erased
  separately; user-exported reports are preserved.
- Headless `computy-cli erase-data --yes`, with diagnostic locking and symlink
  checks. Erasure is not exposed through MCP.
- GitHub release builds for Linux x86-64, Windows x86-64, Intel Mac and Apple
  Silicon, including native CLI archives with license notices and per-platform
  SHA-256 manifests.
- Store distribution guidance and this changelog, covering the project from its
  first local release.

### Changed

- Original Computy code is licensed under GPL-3.0-only; the independent preboot
  component retains its GPLv2 license and corresponding source distribution.
- GitHub Actions are enabled again for pushes, pull requests and manual builds.
  Publishing a version-matching GitHub release builds and attaches downloads.

### Fixed

- A startup crash while resolving application icons on systems with valid
  D-Bus-activated desktop entries containing no executable, reproduced on Ubuntu.
- GNOME dock Quit falling back to window-close behavior and leaving monitoring
  running. Exported application actions now provide an explicit quit request.
- Strict Windows/macOS Clippy checks failing on a Linux-only mutable cache-advice
  variable. Obsolete branch builds are cancelled when a newer push arrives.
- Windows preboot-import compilation and portable USB-test fixture paths, while
  preserving the production rejection of noncanonical USB destinations.
- Consistent LF source checkouts on Windows so formatting checks agree across OSes.

## [0.1.4] - 2026-10-29

### Fixed

- GRUB menu generation failing with `grub_probe: parameter not set` on
  Debian/Ubuntu. Device-probe failure no longer emits a partial menu entry.

### Changed

- Project documentation is maintained in English, including README and agent
  instructions. UI localization remains available in 25 languages.
- Upgrade instructions explain why a running process keeps the previous version
  until it is fully quit and restarted.

### Added

- Isolated GRUB packaging checks with real Debian/Ubuntu libraries and syntax
  validation, plus native window-close/background-monitoring regression checks.

## [0.1.3] - 2026-10-29

### Added

- Three indicator styles: icon + percentage by default, ring, and a filling icon,
  with usage-based colors and explicit unknown values.
- A detailed monitoring popover with process icons and navigation actions.

### Fixed

- Indicators disappearing permanently after toggling RAM or global monitoring
  off and back on. Linux retains its StatusNotifier objects between states.
- Privacy-panel styling and sidebar hover spacing.

## [0.1.2] - 2026-10-29

### Added

- Configurable real-time RAM, CPU, GPU and volume indicators, process ranking,
  and a searchable complete process view.
- Diagnostic reruns from history rows and report dialogs, preserving the original
  and reusing its parameters for a new report.
- USB-search progress and result notifications, hardware-refresh notifications,
  and clearer Secure Boot guidance.

### Fixed

- Linux threads being counted as separate processes, and VRAM aggregation for
  processes present on multiple NVIDIA GPUs.

## [0.1.1] - 2026-10-28

### Added

- Integrated GPLv2 preboot memory component derived from Memtest86+ 9.00, with
  corresponding sources, notices and BIOS/UEFI VM validation.
- Guided USB/no-USB workflows, compatibility checks, separate preparation and
  reboot consent, and a constrained Linux PolicyKit boot helper.

### Fixed

- Successful usable RAM checks showing a neutral result face.
- Ambiguous partial-result labels, explanatory layouts, and preboot instructions.

### Changed

- Automatic GitHub Actions were temporarily disabled during local development.

## [0.1.0] - 2026-10-28

### Added

- Rust diagnostic engine, lightweight Tauri desktop application and native CLI.
- Bounded RAM pattern/inversion checks, SMART/NVMe interpretation, temporary-file
  readback verification, CPU known-answer checks and hardware inventory.
- Component selection, progress, cancellation, stored hardware snapshots,
  report export, history and comparisons.
- Read-only-by-default MCP over stdio and authenticated temporary localhost HTTP,
  with optional explicitly requested Cloudflare tunneling.
- 25 interface languages, right-to-left layouts, system/light/dark themes,
  Computy branding and NDNCI attribution.
- Docker builds, Red → Green → Refactor checks, and real UI screenshots in both
  themes, including diagonal presentation images.
