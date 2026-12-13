//! Scenarios of TSK-012 and later against throwaway repositories built with `git2`.

mod all_releases;
mod author_commit;
mod author_failures;
mod author_refusals;
mod author_support;
pub(crate) mod builder;
mod copy_commit;
mod copy_index;
mod copy_refusals;
mod describe;
mod inspect;
mod link_commit;
mod listing;
mod modes;
mod objects;
mod opening;
mod pins;
mod presets;
mod reading;
mod release_store_contract;
mod shared_digits;
mod symlinks;
