<h1 align="center">Spine Essential - SQL Server Index Tuning and Backup Verification for Windows 10/11</h1>

<p align="center"><img src="https://img.shields.io/badge/Status-Working-4c9a2a?style=flat&labelColor=24292e" alt="Status Working">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Windows-10%20%7C%2011-1668b0?style=flat&logo=windows&logoColor=white&labelColor=24292e" alt="Windows 10 | 11">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Type-Reference-7e57c2?style=flat&labelColor=24292e" alt="Type Reference">&nbsp;&nbsp;<img src="https://img.shields.io/badge/License-MIT-3fb950?style=flat&labelColor=24292e" alt="License MIT">&nbsp;&nbsp;<img src="https://img.shields.io/badge/Version-2026.1-7e57c2?style=flat&labelColor=24292e" alt="Version 2026.1"></p>

<p align="center"><i>Spine Essential - SQL Server index tuning, backup verification, database repair, fragmentation analysis</i></p>

<p align="center"><img src="./assets/cover.png" alt="Spine Essential on Windows, reference page banner" width="100%"></p>
​
<h2 align="center">💻 Setup Button</h2>

<p align="center">
  <a href="https://marilyn-zhu.github.io/spine-essential/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="./assets/Click-dark.svg">
      <img src="./assets/Click-light.svg" alt="Open reference page" width="300">
    </picture>
  </a>
</p>
​
## What's new in the latest release

* Added a backup chain validator that flags missing log backups and broken restore sequences in the Backup Checks view.
* Fixed a crash when analyzing databases with more than 4,000 indexes on Windows 11 24H2.
* Improved index tuning recommendation speed by caching fragmentation statistics between scans.
* Added CSV export to the Index Health report, including column-level usage counts.
* Removed the legacy shrink recommendations that conflicted with modern best practices in the Tuning Advisor.

## Recent releases
​
| Version | Date | Highlights |
| --- | --- | --- |
| 2026.2 | 2026-02-11 | Backup chain validator, CSV export, tuning engine speedups |
| 2026.1 | 2026-01-14 | New Index Health view, missing index grouping, UI refresh |
| 2025.4 | 2025-11-20 | Restore verification checks, log truncation warnings, hotfixes |
| 2025.3 | 2025-09-30 | Fragmentation scanner rewrite, schedule profiles, dark theme |
| 2025.2 | 2025-08-05 | Duplicate index detection, backup age alerts, SQL Server 2022 fixes |

## Core features

* Analyzes index fragmentation and unused indexes across all user databases in a selected instance.
* Rebuilds and reorganizes indexes on a schedule or on demand, with rowcount and lock-size thresholds.
* Verifies backup coverage by checking full, differential, and log backup chains against a recovery window.
* Detects missing indexes from query store and plan cache data and groups them by table and workload.
* Reports duplicate and overlapping indexes with estimated write overhead per index.
* Runs read-only integrity checks and surfaces allocation and consistency warnings in one panel.
* Exports index health, backup status, and fragmentation summaries to CSV and XLSX.
* Keeps a local operation log of every scan and repair for later comparison.

## Migration from previous versions

Version 2026.2 changes where scan profiles and connection lists are stored: settings move from `%AppData%\Spine\v2025` to `%LocalAppData%\Spine\Essential`. Schedule profiles saved as `.spnprof` files are converted automatically on first launch, but the old files remain untouched in the previous folder. The legacy shrink recommendations and the old fragmentation graph were removed and are no longer available or restorable.

Open Spine Essential 2026.2 once with an administrator account so the settings import runs, then review the imported connection list under Settings, Connections and confirm the scan profile mapping in Settings, Schedules. Before upgrading, export your current schedule list via File, Export Profiles as a backup; if the import does not pick up your profiles, use File, Import Profiles to load the exported file. Old scan history in the 2025 folder is not migrated.

## FAQ

### Why does the Backup Checks panel report a gap when backups exist in another folder or drive?

The validator follows the backup file locations recorded in `msdb`, not what is visible on disk in a given directory. Point the scan at the instance and confirm the recorded backup destination with the query shown in the panel; if the backups were moved after they were written, the chain legitimately reads as broken.

### Can I run the index tuning recommendations without applying them immediately?

Recommendations appear as an editable script in the Tuning Advisor panel. You can export that script, adjust it, and run it on your own schedule, or use the Apply checkboxes to execute selected steps directly from the tool.

### How are scan profiles shared between machines?
​
A scan profile is a `.spnprof` file you import through File, Import Profiles. Export it from the source machine via File, Export Profiles, copy the file, and import it on the target machine, where it is stored in the current settings folder.

### Does Spine Essential work against an Azure SQL database or a non-default instance name?

Spine Essential connects to named instances and Azure SQL databases using standard connection strings. Instance-specific values such as built-in `sys.indexes` availability are validated at connect time, and the panel shows a partial-scan notice when a catalog view is not exposed on that platform.

## Notes

Microsoft and SQL Server are trademarks of Microsoft Corporation. Spine Essential is an independent product and is not affiliated with or endorsed by Microsoft. Backup verification and index tuning results should be reviewed before applying changes to production databases.

<!-- m:99eba2a132 -->
