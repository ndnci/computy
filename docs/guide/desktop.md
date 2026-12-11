# Desktop application

A tour of the application. Every screenshot is taken by
[GitHub Actions](https://github.com/ndnci/computy/actions/workflows/screenshots.yml) from the
current code, in English, on a fictional demo machine; they follow the site's light or dark theme
and open full size on click.

## Overview

The overview summarizes the machine — memory, storage, processor — and the latest assessment.
**Refresh hardware info** in the header rereads the inventory; it does not update the
application.

<Screenshot name="overview" alt="The overview" />

## Diagnostics

Tick the components to check and choose a profile. The same settings can be rerun later from the
history to create a new, comparable report. See [Diagnostics](./diagnostics) for what each check
does and does not prove.

<Screenshot name="diagnostics" alt="Choosing a diagnostic" />

When the diagnostic ends, every check shows its status, measurements and limits. Unavailable
checks reduce coverage instead of counting as successes.

<Screenshot name="result" alt="A finished diagnostic" />

<Screenshot name="report" alt="A saved report" />

## Your hardware

Memory, storage and processor pages show what the operating system and firmware report —
modules, maximum capacity, transfer rates, volumes, sensors — with the source of each value.

<Screenshot name="memory" alt="Memory details" />

<Screenshot name="storage" alt="Storage volumes" />

<Screenshot name="cpu" alt="Processor and temperatures" />

## Processes

The complete, searchable and sortable process list, with CPU, memory, disk and GPU measurements
where the platform exposes them. See [System tray monitoring](./monitoring#meaning-of-measurements).

<Screenshot name="processes" alt="The process list" />

The tray panel opens from an indicator with the ten heaviest processes:

<Screenshot name="tray-panel" alt="The memory panel of the system tray" />

## History and comparison

Every report keeps a hardware snapshot. Rows open the report; checkboxes select reports to
compare, two to four at a time. Comparisons warn when machines, sources, parameters or conditions
differ.

<Screenshot name="history" alt="History" />

<Screenshot name="compare" alt="Comparing two reports" />

## Cleanup and applications

Cleanup always starts with a preview of the exact files; nothing is removed before you confirm.
Installed applications can be launched, revealed and removed through their package manager. See
[Cleanup, applications and fans](./maintenance).

<Screenshot name="clean" alt="A cleanup preview" />

<Screenshot name="applications" alt="Installed applications" />

<Screenshot name="fans" alt="Fan sensors" />

## Preferences

Theme, language, diagnostic defaults, tray indicators, wireless batteries, updates, startup and
data erasure.

<Screenshot name="settings" alt="Preferences" />
