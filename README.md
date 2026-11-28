<h1 align="center">Hitmanpro Alert - Anti-Ransomware and Exploit Shield for Windows 10/11</h1>

<p align="center"><i>Hitmanpro Alert is a behavior-based endpoint protection utility that runs alongside your existing antivirus to intercept ransomware, exploit kits, and credential theft in real time. This page documents the console, tray controls, CLI helper, and configuration paths that admins and power users need for deployment and troubleshooting on Windows 10/11.</i></p>

<p align="center"><img src="https://img.shields.io/badge/Status-Active-4c9a2a?style=flat" alt="Status Active">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7c3aed?style=flat" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-44cc11?style=flat" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-v1.0-23a5d5?style=flat" alt="Version v1.0"></p>

<p align="center"><img src="./assets/cover.png" alt="Hitmanpro Alert on Windows, reference page banner" width="100%"></p>

<p align="center">
  <a href="https://rahulsokolov4902.github.io/hitmanpro-alert/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>

## Table of Contents

<p align="center"><a href="#overview">Overview</a> &nbsp;|&nbsp; <a href="#requirements">Requirements</a> &nbsp;|&nbsp; <a href="#key-features">Key Features</a> &nbsp;|&nbsp; <a href="#configuration">Configuration</a> &nbsp;|&nbsp; <a href="#mode-comparison">Mode Comparison</a> &nbsp;|&nbsp; <a href="#keyboard-shortcuts">Keyboard Shortcuts</a> &nbsp;|&nbsp; <a href="#command-line-options">Command-Line Options</a> &nbsp;|&nbsp; <a href="#troubleshooting">Troubleshooting</a> &nbsp;|&nbsp; <a href="#faq">FAQ</a> &nbsp;|&nbsp; <a href="#notes">Notes</a></p>

## Overview

Hitmanpro Alert layers runtime behavioral interception on top of signature-based scanning, so it evaluates what processes actually do rather than only what they look like at rest.

### What It Does

Monitors process creation, memory injection, and file encryption entropy in-kernel, then suspends or kills behaviors that match ransomware and exploit heuristics. It also hardens browser sessions against man-in-the-browser credential hooks and locks protected folders against unauthorized writes.

### Who It Is For

IT administrators, security-conscious power users, and small-business operators who already run a conventional antivirus and want a secondary behavior shield without replacing their existing AV stack. It is also used on shared workstations where browser credential theft is the primary risk.

### What Ships in the Build

The installer delivers the HitmanPro.Alert service, the system-tray controller, a scan console, and the `HitmanProAlert.exe` helper binary used for scripted scans and policy deployment.

## Requirements

| Spec | Minimum | Recommended |
|---|---|---|
| OS | Windows 10 version 1809 (x64) | Windows 11 22H2 or later |
| CPU | Dual-core 1.6 GHz with SSE2 | Quad-core 2.5 GHz or faster |
| RAM | 2 GB | 8 GB |
| Display | 1024x768 | 1920x1080 |
| Storage | 250 MB free | 1 GB free (logs, quarantine) |
| Firmware | UEFI with Secure Boot available | UEFI Secure Boot enabled, TPM 2.0 |
| Coexistence | No other HIPS kernel driver | Allowlisted alongside Microsoft Defender |

## Key Features

* **Ransomware Behavior Block** , suspends and terminates processes that mass-modify files with high entropy deltas.
* **Exploit Mitigation** , applies per-process mitigations (DEP, ASLR, CFG, ACG) to browsers and document readers.
* **Credential Theft Guard** , intercepts browser memory reads and keystroke hooks targeting saved passwords.
* **Safe Browsing Lock** , isolates browser sessions during checkout and banking flows.
* **Protected Folders** , blocks write access to user-defined directories by untrusted processes.
* **Keystroke Encryption** , scrambles input at the driver layer before it reaches browser form fields.
* **Application Lockdown** , restricts execution to a signed or hash-approved allowlist.
* **Tamper Protection** , prevents the service and driver from being stopped or unloaded by non-admins.

## Configuration

| Path | Purpose |
|---|---|
| `%PROGRAMDATA%\HitmanPro.Alert\` | Service configuration, policy store, and signed policy templates |
| `%PROGRAMDATA%\HitmanPro.Alert\Logs\` | Runtime event log, blocked-action log, and driver diagnostics |
| `%PROGRAMDATA%\HitmanPro.Alert\Quarantine\` | Suspended and quarantined binaries |
| `%LOCALAPPDATA%\HitmanPro.Alert\` | Per-user tray settings and UI state |
| `%APPDATA%\HitmanPro.Alert\` | Per-user scan history and excluded paths |
| `%PROGRAMDATA%\HitmanPro.Alert\Updates\` | Staged definition and version updates |

| Setting | Default | Notes |
|---|---|---|
| Real-time protection | On | Toggle from tray; disabling requires admin and logs an event |
| Exploit mitigation level | Balanced | Options: Off, Balanced, Aggressive (may break legacy apps) |
| Protected folders | User folders | Add custom directories in the console under Protection |
| Update channel | Stable | Switch to Beta for pre-release definitions |
| Auto-start with Windows | Enabled | Registry-backed; managed via tray or policy |
| Log verbosity | Info | Set to Debug for driver tracing; increases disk writes |
| Telemetry / cloud lookups | Enabled | Anonymous hash and reputation queries only |

## Mode Comparison

| Mode | Scan Scope | Behavior Blocking | CPU Impact | Memory | Best For |
|---|---|---|---|---|---|
| Passive | On-demand only | Off | Under 1% idle | ~60 MB | Laptops on battery, servers with fixed workloads |
| Standard | Real-time process | Ransomware + exploits | 2-4% busy | ~120 MB | Daily desktop and browsing use |
| Aggressive | Full process + memory | All categories + lockdown | 5-9% busy | ~200 MB | High-risk browsing, kiosks, shared PCs |
| Custom | User-selected rules | Per-rule | Varies | ~140 MB | Managed fleets with policy templates |

## Keyboard Shortcuts

| Action | Shortcut |
|---|---|
| Open HitmanPro.Alert console | `Ctrl + Alt + H` |
| Run quick scan | `Ctrl + Shift + S` |
| Toggle real-time protection | `Ctrl + Alt + P` |
| Add current process to allowlist | `Ctrl + Shift + A` |
| Open quarantine | `Ctrl + Alt + Q` |
| Copy last blocked-event details | `Ctrl + C` on selected log row |
| Refresh event log | `F5` |
| Export log to CSV | `Ctrl + E` |
| Open tray menu | `Right-click` tray icon |
| Exit tray UI (service stays) | `Alt + F4` from tray menu |

## Command-Line Options

| Flag | Argument | Purpose |
|---|---|---|
| `--scan` | `<path>` | Run an on-demand scan against a file or folder |
| `--quick` | none | Execute the default quick scan profile |
| `--full` | none | Execute a full system scan |
| `--policy` | `<file.xml>` | Import a signed policy template |
| `--exclude` | `<path>` | Add a path to the exclusion list |
| `--mode` | `passive` / `standard` / `aggressive` | Set runtime protection mode |
| `--logs` | `<dir>` | Redirect log output to a directory |
| `--silent` | none | Suppress UI and progress output for scripting |

```bash
HitmanProAlert.exe --scan "C:\Users\Public\Downloads" --mode standard --logs "%PROGRAMDATA%\HitmanPro.Alert\Logs" --silent
```

| Exit Code | Meaning |
|---|---|
| 0 | Scan completed, no threats found |
| 1 | Threats found and remediated |
| 2 | Threats found, remediation requires reboot |
| 3 | Invalid argument or missing policy file |
| 4 | Service not running or access denied |

## Troubleshooting

### Tray icon missing after update

The service starts but the tray controller does not appear, so settings are unreachable from the desktop.

1. Open Task Manager and confirm `HitmanProAlert.exe` (tray) and the service are both running.
2. Restart the service from an elevated `services.msc` session.
3. Sign out and back in to refresh the notification area.
4. If still missing, check `%PROGRAMDATA%\HitmanPro.Alert\Logs\` for a tray controller crash entry.
5. Re-run the installer with the repair option.

### Aggressive mode breaks a line-of-business app

An internal application crashes or fails to launch only after switching to Aggressive mode.

1. Open the console, go to Protection, and locate the affected process.
2. Add the executable to the per-app allowlist with its hash pinned.
3. Narrow the mitigation set for that app rather than disabling all protections.
4. Reproduce the crash to confirm the mitigation was the cause.
5. Export the custom rule and apply it via `--policy` on other endpoints.

### Ransomware block triggers on a legitimate backup tool

Backup or sync software that rewrites files en masse is flagged as ransomware behavior.

1. Confirm the tool's signing certificate in the blocked-event log.
2. Add the publisher or hash to the allowlist under Protected Folders exclusions.
3. If the tool writes to protected folders, add those paths as write-authorized.
4. Re-run the backup and verify no block events appear.
5. Document the exclusion in your fleet policy rather than on a single machine.

### Secure Boot or hypervisor conflict on Windows 11

Alerts about driver integrity or virtualization feature conflicts appear at boot.

1. Verify Secure Boot and TPM are enabled in UEFI firmware settings.
2. Check whether Hyper-V or Windows Sandbox is active, then review the driver conflict note in the log.
3. Update to the latest HitmanPro.Alert build for the current Windows 11 servicing branch.
4. Temporarily disable the conflicting virtualization feature to isolate the cause.
5. Re-enable features one at a time and confirm the alert stays clear.

## FAQ

### Can HitmanPro.Alert run alongside Microsoft Defender without disabling Defender?

Yes. It is designed as a secondary layer, and Defender remains the primary signature scanner. Register on the Defender allowlist to prevent performance overhead from dual real-time scanning.

### Does the keystroke encryption work inside browser password fields?

It encrypts input at the driver level for supported browsers and form fields, so intercepted keystrokes read as scrambled text to hooks below the driver. Coverage depends on the browser build and is listed per-release in the changelog.

### How do I roll out a single policy to many Windows endpoints?

Export the configuration from the console as a signed XML template, then distribute it and apply with `HitmanProAlert.exe --policy <file.xml> --silent`. Deploy through your usual endpoint management tool.

## Notes

HitmanPro and HitmanPro.Alert are trademarks of Sophos Limited. This page is documentation for the Windows 10/11 build and does not redistribute binaries or imply vendor endorsement. Feature availability can change between releases.