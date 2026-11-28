<h1 align="center">Superantispyware Pro - Anti-Malware Scanner and Real-Time Blocker for Windows 10/11</h1>

<p align="center"><i>A commercial anti-spyware suite that combines on-demand scanning, real-time process blocking, and remediation tooling. This page documents setup requirements, configuration paths, scan modes, command-line switches, and fixes for common Windows 10/11 issues faced by admins and power users.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-3fb950?style=flat&labelColor=555" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-3178c6?style=flat&logo=windows&logoColor=white&labelColor=555" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-6366f1?style=flat&labelColor=555" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-1f6feb?style=flat&labelColor=555" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-2ea44f?style=flat&labelColor=555" alt="Version 2026.1"></p>

<p align="center"><img src="./assets/cover.png" alt="Superantispyware Pro on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://valentinaapp359.github.io/superantispyware-pro/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#scan-mode-comparison">Scan Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Superantispyware Pro is the paid tier of the SUPERAntiSpyware engine, offering scheduled and on-demand scanning plus resident blocking of malicious processes on Windows 10 and 11. The sections below document how it behaves, where it stores state, and how to drive it from the GUI and command line.

### What It Does

Scans memory, registry, files, and running processes for spyware, adware, trojans, rootkits, and potentially unwanted programs, then quarantines or removes detections. The Pro tier adds real-time protection that intercepts suspicious process launches before they execute.

### Who It Is For

Windows administrators, help-desk technicians, and power users who need a second-opinion scanner alongside a primary antivirus, or who want a lightweight resident blocker for adware and PUP cleanup on shared or family machines.

### What Ships in the Build

The installer deploys the main GUI application, the background service (SAS Core), the update component, and a repair helper. Definitions arrive via the signature updater; no separate definition package is required.

## Requirements

| Spec | Minimum | Recommended |
|------|---------|-------------|
| OS | Windows 10 (1809) 64-bit | Windows 11 23H2 or later |
| CPU | 1.0 GHz single-core | 2.0 GHz dual-core or better |
| RAM | 1 GB | 4 GB or more |
| Display | 1024 x 768 | 1920 x 1080 |
| Storage | 500 MB free | 2 GB free for logs and quarantine |
| Definition updates | Outbound HTTPS to update hosts | Persistent broadband connection |

## Key Features

* **Real-Time Process Blocking** , intercepts process launches and terminates those matching known malicious signatures before execution.
* **Custom Scan Profiles** , defines include and exclude paths, memory regions, and registry hives per profile.
* **Scheduled Scans** , triggers full, quick, or custom scans at a configured time and frequency via Windows Task Scheduler integration.
* **Quarantine Manager** , isolates detections in a password-protectable store and restores them on demand.
* **Signature Updater** , polls definition servers on a configurable interval and applies delta updates without a reboot.
* **Repair Console** , resets broken registry keys, network settings, and browser policies altered by adware.
* **Scan Ignore List** , excludes trusted folders and executables from future detections.
* **Log Export** , writes scan and threat logs as plain text or CSV for ticketing and audit trails.

## Configuration

| Path | Purpose |
|------|---------|
| `%PROGRAMDATA%\SUPERAntiSpyware\` | Core database, detection engine cache, and global configuration |
| `%PROGRAMDATA%\SUPERAntiSpyware\Logs\` | Scan logs, threat history, and repair console output |
| `%PROGRAMDATA%\SUPERAntiSpyware\Quarantine\` | Encrypted quarantine store for removed threats |
| `%LOCALAPPDATA%\SUPERAntiSpyware\` | Per-user GUI state, window layout, and last-scan cache |
| `%APPDATA%\SUPERAntiSpyware\` | Per-user preferences including ignore list and custom scan profiles |
| `%PROGRAMDATA%\SUPERAntiSpyware\Updates\` | Staged definition files awaiting activation |

| Setting | Default | Notes |
|---------|---------|-------|
| Real-time protection | Enabled | Toggle in Settings, controls resident process blocking |
| Scan schedule | Weekly, Sunday 02:00 | Editable; can run as a Windows scheduled task |
| Definition update interval | Every 4 hours | Values from 1 hour to 24 hours |
| Quarantine password | None | Set a password to prevent unauthorized restore |
| Log retention | 30 days | Range 7 to 180 days |
| Telemetry and usage reporting | Enabled | Disable to stop diagnostic uploads |
| Scan priority | Below normal | Raise to normal for faster scans at higher CPU cost |

## Scan Mode Comparison

| Mode | Avg. scan time (500 GB SSD) | CPU load | Coverage | When to pick |
|------|-----------------------------|----------|----------|--------------|
| Quick Scan | 3 to 6 min | 15 to 25% | Memory, startup, common registry, temp files | Routine daily check |
| Full Scan | 35 to 90 min | 40 to 70% | All fixed drives, registry, memory | Weekly deep sweep |
| Custom Scan | Varies | Configurable | User-selected paths and hives | Targeted cleanup after an incident |
| Critical Point Scan | 8 to 15 min | 40 to 60% | System restore points and prefetch | Post-infection forensics |
| Real-Time Scan | Continuous | 2 to 5% baseline | On-access process and file events | Resident protection, default on |

## Keyboard Shortcuts

| Action | Shortcut |
|--------|----------|
| Start quick scan | `Ctrl + Q` |
| Start full scan | `Ctrl + F` |
| Stop active scan | `Esc` |
| Open Settings | `Ctrl + ,` |
| Open Quarantine Manager | `Ctrl + Shift + Q` |
| Check for definition updates | `F5` |
| Export current scan log | `Ctrl + E` |
| Toggle ignore list view | `Ctrl + I` |
| Copy selected detection path | `Ctrl + C` |
| Minimize to system tray | `Ctrl + M` |

## Command-Line Options

| Flag | Argument | Purpose |
|------|----------|---------|
| `-scan` | `quick` , `full` , `custom` | Launches the specified scan mode |
| `-path` | Directory path | Limits a custom scan to the given path |
| `-update` | None | Forces a definition update and exits |
| `-silent` | None | Runs without GUI prompts for scripted use |
| `-quarantine` | File path | Moves a file directly into the quarantine store |
| `-restore` | Quarantine item ID | Restores a previously quarantined item |
| `-log` | File path | Writes scan output to the specified log file |
| `-exitcode` | None | Emits an exit code matching the scan result |

```bash
"C:\Program Files\SUPERAntiSpyware\SUPERAntiSpyware.exe" -scan full -silent -log "%PROGRAMDATA%\SUPERAntiSpyware\Logs\scheduled.log" -exitcode
```

| Exit Code | Meaning |
|-----------|---------|
| 0 | No threats detected |
| 1 | Threats detected and remediated |
| 2 | Threats detected, manual action required |
| 3 | Scan aborted or interrupted |
| 4 | Definition update or license error |

## Troubleshooting

### Real-time protection turns off after reboot

The resident service fails to start because a third-party antivirus blocks its driver load.

1. Open Windows Security and confirm the primary antivirus is not blocking SAS Core.
2. Add `C:\Program Files\SUPERAntiSpyware\` to the primary AV's exclusions list.
3. Set the SAS Core service startup type to Automatic in `services.msc`.
4. Reboot and confirm the tray icon shows a green shield.

### Scan stalls at "Initializing memory scan"

A corrupt cache or locked memory region halts the initialization phase.

1. Close the GUI and stop the SAS Core service.
2. Delete the contents of `%PROGRAMDATA%\SUPERAntiSpyware\Cache\`.
3. Restart the service and launch a quick scan to rebuild the cache.
4. If the stall persists, run the Repair Console to reset engine settings.

### Definition updates fail with error 0x80072EE2

The update component cannot reach the definition server, often due to a proxy or TLS interception.

1. Confirm the system clock and timezone are correct.
2. Test outbound HTTPS to the update host from a browser.
3. Add the update host to any proxy or firewall allowlist.
4. Disable TLS inspection for `SUPERAntiSpyware.exe` on the network gateway.

### Quarantine restore fails for a protected item

The item was removed by a Windows Defender sweep or the file path is locked.

1. Verify the file still exists in `%PROGRAMDATA%\SUPERAntiSpyware\Quarantine\`.
2. Add the restore destination folder to your primary AV's exclusions.
3. Run the GUI elevated so it can write to protected paths.
4. If the entry is missing, recover it from the quarantine backup in the same folder.

## FAQ

### Does real-time protection conflict with Windows Defender?

Superantispyware Pro is designed to load alongside Windows Defender as a second-opinion scanner. On Windows 11 the Defender engine may still register as your primary AV; keep both running and add SAS to Defender's exclusions if you see repeated detections on the same files.

### Can scans run without a logged-in user?

Yes. Register the scheduled task to run under the SYSTEM account in Task Scheduler. The `-silent` flag suppresses all GUI prompts, so full scans complete on servers or kiosk machines without an interactive session.

### Where are detection signatures stored, and can I import them offline?

Definitions live in `%PROGRAMDATA%\SUPERAntiSpyware\Updates\` after download. For air-gapped hosts, copy the staged update folder from a networked machine and place it in the same path before restarting SAS Core.

## Notes

Superantispyware and SUPERAntiSpyware are trademarks of Support.com, Inc. or its affiliates. All other product names are the property of their respective owners. Behavior and paths reflect current Windows 10/11 builds and may shift between releases.