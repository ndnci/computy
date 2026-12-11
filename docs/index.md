---
layout: home

hero:
  name: Computy
  text: Understand your hardware.
  tagline: A native desktop application, command line and MCP server to inspect, test and track your computer. No account, no usage tracking — your history stays on your machine.
  image:
    src: /logo.png
    alt: The Computy logo

heroActions:
  - theme: brand
    text: Get started
    link: /guide/getting-started
    icon: rocket
  - theme: alt
    text: Download
    link: https://github.com/ndnci/computy/releases/latest
    icon: download
  - theme: alt
    text: View on GitHub
    link: https://github.com/ndnci/computy
    icon: github

featureCards:
  - icon: activity
    link: /guide/diagnostics
    title: Honest diagnostics
    details: RAM patterns and inversions, SMART/NVMe telemetry, a synchronized file round trip and CPU known-answer checks. Missing information stays missing — never a fake success.
  - icon: history
    link: /guide/desktop#history-and-comparison
    title: History and comparison
    details: Each report keeps a hardware snapshot. Rename, export JSON, rerun with the same settings and compare two to four reports side by side.
  - icon: chart
    link: /guide/monitoring
    title: Live tray monitoring
    details: RAM, CPU, GPU, volumes and wireless device batteries in the system tray, with the top processes one click away.
  - icon: broom
    link: /guide/maintenance
    title: Cleanup with a dry run
    details: Review every file before anything is removed, combine AND/OR/NOT filters, inspect unused Docker objects and manage installed applications.
  - icon: robot
    link: /guide/mcp
    title: CLI and AI agents
    details: The same engine from the terminal or an MCP client. Read-only by default; diagnostics and history writes need explicit flags.
  - icon: cpu
    link: /guide/introduction#a-native-application
    title: Native and light
    details: Rust and GPUI, drawn on the GPU. No web engine, no Chromium, no WebView. Linux, Windows and macOS, in 25 languages, light or dark.
---

## Light and dark

<Screenshot name="overview" alt="The Computy overview" />
