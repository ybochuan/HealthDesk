<div align="center">

# HealthDesk

**A health management platform for individuals and families**

[![CI](https://img.shields.io/github/actions/workflow/status/ybochuan/HealthDesk/main-regression.yml?branch=main&label=CI&color=0e7c86)](https://github.com/ybochuan/HealthDesk/actions)
[![License](https://img.shields.io/badge/license-Apache--2.0-0e7c86)](LICENSE)
[![Tauri](https://img.shields.io/badge/Tauri-2-147a8a)](https://tauri.app)
[![Rust](https://img.shields.io/badge/Rust-core-147a8a)](https://www.rust-lang.org)
[![Vue](https://img.shields.io/badge/Vue-3-147a8a)](https://vuejs.org)
[![Platform](https://img.shields.io/badge/platform-Windows-147a8a)](#current-status)

[中文](README.md) | [English](README.en.md)

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="docs/assets/v33-workspace-dark.png">
  <img src="docs/assets/v33-workspace-light.png" alt="HealthDesk workspace (synthetic data example)" width="860">
</picture>

</div>

HealthDesk is a local-first tool for recording, organizing, and referencing personal and family health information. Health records stay in encrypted storage on your own machine, with no cloud account required. Networking, external providers, private spaces, and account permissions are each managed within their own boundaries.

## Highlights

### One record for the whole family

Each family member has an independent encrypted space. Measurements, checkup reports, illness courses, visits, and medication records are organized per person, with year-over-year comparison at a glance. The sidebar switches between members and separates overview, records, checkup files, calendar, sleep, routine, illness and symptoms, visits, medication and reactions, exercise, and visit summaries.

<div align="center">
<img src="docs/assets/readme/feature-family-nav.png" alt="Member navigation and family record (synthetic data example)" width="360">
</div>

### Your data stays with you

Local-first by design. Each member gets a separate SQLCipher-encrypted database, encrypted backups are portable, and no cloud account is involved. Accounts exist only on this computer, and data stays on this machine.

<div align="center">
<img src="docs/assets/v33-auth-light-dark.png" alt="Sign-in window in light and dark themes (design mockup)" width="720">
</div>

<p align="center"><sub>Sign-in window design mockup, light and dark themes</sub></p>

### No retyping reports

Import a checkup report and verify it side by side; export a visit summary to take to your doctor. Today's schedule brings together medication reminders, follow-up plans, routine reminders, and checkup items awaiting verification.

<div align="center">
<img src="docs/assets/readme/feature-today-checkup.png" alt="Today's schedule and checkup items to verify (synthetic data example)" width="480">
</div>

### Records, not diagnosis

No risk scores and no medication advice. HealthDesk is a tool for recording, organizing, and reference. Common metrics are shown as trends only: blood pressure, heart rate, blood glucose, temperature, and weight.

<div align="center">
<img src="docs/assets/readme/feature-metrics.png" alt="Common metric trend cards (synthetic data example)" width="720">
</div>

<div align="center">
<img src="docs/assets/readme/feature-blood-pressure.png" alt="Blood pressure trend overview (synthetic data example)" width="720">
</div>

## Features

| Area | Details |
| --- | --- |
| Family members & overview | Account and family member management; independent record per member; trend, body, and activity overview; health calendar; quick search |
| Daily records | Daily measurements (blood pressure, heart rate, blood glucose, temperature, weight, etc.); sleep records; routine records; exercise records with TCX import; diet records; oral-health records |
| Checkup reports | Checkup files; report import; side-by-side verification; pending-verification reminders; year-over-year comparison |
| Illness & visits | Illness courses and symptoms; medication records; adverse reactions; visit records; follow-up plans and to-dos; visit summary export |
| Family medicine cabinet & reference | Account-level shared family medicine cabinet; offline medical reference |
| Backup & export | Encrypted member backup and restore; encrypted family backup and restore; encrypted medicine-cabinet backup and restore; CSV export; JSON export |

## Architecture

```mermaid
flowchart TB
    subgraph Desktop["Windows desktop (Tauri 2)"]
        UI["Vue 3 / TypeScript frontend<br/>p1/web"]
        Core["Rust native core<br/>p1/core"]
        UI -->|"Closed Tauri IPC set<br/>command allowlist"| Core
    end
    Core --> Account["Account domain<br/>SQLCipher"]
    Core --> Member["Per-member domains<br/>SQLCipher"]
    Core --> Cabinet["Family medicine cabinet<br/>account-level shared domain"]
    Core --> Private["Private space domain<br/>separately encrypted (candidate, off by default)"]
    Core --> Ref["Medical reference<br/>separate SQLite"]
    Core --> Export["Plaintext CSV / JSON export<br/>kept separate from encrypted backup"]
```

| Layer | Technology | Notes |
| --- | --- | --- |
| Desktop shell | Tauri 2 | Windows desktop app, frontend hosted in WebView2 |
| Frontend | Vue 3 / TypeScript (`p1/web`) | UI and interaction; no direct access to data files |
| Native core | Rust (`p1/core`) | Business logic, encryption, backup/restore, import/export |
| Interface | Closed Tauri IPC set | Frontend-backend command allowlist; unregistered commands cannot be invoked |
| Storage | Multi-domain SQLite / SQLCipher | Account, per-member, family medicine cabinet, private space, and medical reference domains are kept separate |
| Credentials | Windows credential protection | Key material protected by the OS credential mechanism |
| Backup | Encrypted backup vs. plaintext export | Encrypted backups are portable and restorable; CSV / JSON are plaintext exports |

Domains stay separate: account, per-member, family medicine cabinet, private space, and medical reference data are never mixed. Candidate capabilities (private space, weather / AI, mobile access) are off by default, with related commands compile-isolated or rejected at runtime.

## Current status

> [!NOTE]
> HealthDesk is currently a Windows desktop engineering candidate in small-scale, non-commercial testing. It is not a formal release.

- A Windows desktop engineering candidate in small-scale, non-commercial testing. It is not a formal release; the P5 mobile client remains in later-stage planning.
- Gates for formal distribution, code signing, and real provider authorization have not yet been passed. The existence of this source repository does not imply the installer is licensed for distribution.
- Candidate capabilities such as private space, weather / air / location, AI analysis, and mobile access are off by default and not formally available.
- Not for medical diagnosis, risk scoring, or as a substitute for professional medical advice.

> [!IMPORTANT]
> HealthDesk only records and organizes. It provides no medical diagnosis, risk scoring, medication or treatment recommendations, and is not a substitute for professional medical advice.

## Documentation

Most project documentation is currently in Chinese.

- [Product and interaction design](docs/01-产品与交互设计.md)
- [Desktop final engineering acceptance and remaining gates](docs/34-桌面最终工程收尾验收.md)
- [Project progress](PROGRESS.md) · [Collaboration guide](AGENTS.md)
- [Third-party licenses and sources](THIRD-PARTY-NOTICES.md)

## Development and testing

| Item | Notes |
| --- | --- |
| Target platform | Windows desktop |
| Toolchain | Rust and Node; see [AGENTS.md](AGENTS.md) for versions and setup |
| Frontend | Vue 3 / TypeScript in `p1/web` |
| Native core | Rust in `p1/core` |
| Dependencies | Ordinary, offline, lockfile-pinned dependencies; no ad-hoc unpinned fetches |
| Data | Development and testing use synthetic records only, never real health records |
| Verification | See [AGENTS.md](AGENTS.md) and the project acceptance documents for frontend, contract, browser, and native regression runs |
| CI | GitHub Actions main regression (`main-regression`) covering frontend, browser suites, and native builds |
| Boundaries | Engineering-candidate builds are verified separately from formal distribution, signing, and real provider authorization |

Commands are maintained in [AGENTS.md](AGENTS.md); this page deliberately does not duplicate a command list, to avoid drifting from the repository's actual workflow.

## Licensing

HealthDesk's own source code (including its own test code, build scripts, and technical documentation) is licensed under the [Apache License, Version 2.0 (Apache-2.0)](LICENSE). Copyright 2026 HealthDesk contributors. Applicable files retain their original copyright and source information. The official English LICENSE text governs.

Apache-2.0 permits use, modification, and redistribution of the original code (including commercial use), subject to the license conditions. The project's current small-scale, non-commercial testing positioning does not limit the lawful source-code rights granted by the license. It does not mean the current program, service accounts, or installer have met public or commercial release conditions.

- Third-party dependencies and files that already carry explicit licenses remain under their own licenses and are not relicensed by this project.
- No trademark license is granted for the HealthDesk name, logo, or graphic brand. The Kaushan Script font is under its separate SIL OFL 1.1 license; other brand assets are governed by their explicit rights.
- The medical reference database, external reports, weather data, other service results, and third-party models/runtimes are not automatically licensed under the source code's Apache-2.0 license; their corresponding rights and use restrictions apply.
- Real health records, identities, backups, tokens, API keys, and service accounts of users and families are not covered by this project's open-source licensing and must not be committed or distributed.
- [NOTICE](NOTICE) / [THIRD-PARTY-NOTICES](THIRD-PARTY-NOTICES.md) / [Licensing and distribution review](docs/35-开源许可与分发审查.md).

Open-source software licensing is separate from HealthDesk's medical-content review, provider access rights, privacy obligations, trademark rights and the approval of Windows binary distribution.
