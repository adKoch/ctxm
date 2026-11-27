# metrics-files-size-cap
Proposed by: inspector, task `AD-REQ-009-A10-counted-calls` (AD-A11 round 1). Placed: AD-B7 (main: network-security rule 1; a refusal that writes nothing).

"Proposed: cap the size of `tasks.csv` and `counted.csv` before `--rawfile` reads them, as plans are capped at 4 MiB, because both are committed files another tool or person may edit, and today a huge one is read whole into memory (network-security rule 1)."
