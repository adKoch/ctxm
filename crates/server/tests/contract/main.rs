//! `ctxm serve` answers the API contract: every operation is called over HTTP on a temporary
//! home, library and projects, each reply is checked against `docs/api/openapi.yaml` (status and
//! schema), and what it reports is compared with what the `ctxm` command prints for the same
//! library and project (REQ-001 section 4.8; `docs/api/README.md`). Needs the binary built, the
//! UI too for the page tests (`scripts/build.sh`).

mod author_check;
mod author_check_guards;
mod author_library_state;
mod author_reads;
mod author_refusals;
mod author_support;
mod author_writes;
mod clash_support;
mod cli;
mod description_writes;
mod draft_commit_pins;
mod draft_pins;
mod draft_support;
mod drafts;
mod incoming_pins;
mod library;
mod library_writes;
mod lineage;
mod oracle;
mod plan_clashes;
mod plan_clashes_abuse;
mod plan_clashes_guards;
mod presets;
mod projects;
mod query_calls;
mod query_fields;
mod query_required;
mod resolution;
mod schema;
mod self_check;
mod several_templates;
mod version_grammar;
mod versions;
mod versions_refusals;
mod versions_support;
mod versions_writes;
mod withheld;
mod withheld_rendered;
mod words;
