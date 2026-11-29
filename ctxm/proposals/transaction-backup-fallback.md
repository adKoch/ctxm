# transaction-backup-fallback

Proposed by: inspector, task v0.8-pre-rc-fixes (inspection r1).

Proposed: in `crates/project-fs/src/transaction.rs:142-151`, refuse the fallback rename whenever the backup name is taken, whatever error `hard_link` gave, because on a system that reports another error first a stray file at the backup name would be replaced.
