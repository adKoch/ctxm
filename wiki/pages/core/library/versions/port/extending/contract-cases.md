---
covers: [crates/core/tests/contract/release_store/**, crates/core/src/library/tests/release_store_contract.rs, crates/library-git/src/tests/release_store_contract.rs, crates/library-git/src/tests/objects.rs, crates/library-git/src/tests/shared_digits.rs]
reviewed: 2026-11-29
---
# Shared contract cases

How one set of contract cases runs on a port's in-memory double and on its adapter, how to add a case or a side, and how
the next port gets its own set (`.claude/rules/multi-component.md`, rule 12).

## How it works
- The cases of the versions port are `crates/core/tests/contract/release_store/`: `mod.rs` (the `ContractSide` trait and
  what the cases share), `reads.rs` (`ReleaseStore`), `writes.rs` (`ReleaseWriter`). The folder is no test target and
  belongs to neither crate's module tree.
- A **side** is a test module named `release_store_contract.rs`: the core's (`crates/core/src/library/tests/`, on
  `MemoryLibrary`) and the git adapter's (`crates/library-git/src/tests/`, on `GitLibrary`). It does three things:
  1. names the port's module `port`: `use crate::library as port;` in the core, `use ctxm_core::library as port;` in an
     adapter;
  2. defines `Side` and implements `cases::ContractSide` for it;
  3. includes the cases as its child: `#[path = "…/core/tests/contract/release_store/mod.rs"] mod cases;`.
- The case files reach the port and the side only through `super` (`super::port`, `super::Side`), so one text compiles
  in both crates. No crate is added and no dependency edge: the double stays under `cfg(test)` in the core.
- `ContractSide` builds every state a case needs, in the port's terms: `holding_coding`, `with_commit`, `with_release`,
  `with_commits_sharing_digits`; `store()` is the side's implementation, `commit()` the library's identifier now,
  `kept()` everything a write could change. How a side holds a state stays behind the trait: the double's ids all start
  `SHARED_PREFIX`; the adapter stores a commit sharing the head's first four digits, five where another object has
  four (`tests/objects.rs`, `tests/shared_digits.rs`). Its ids are fixed: no failure by chance.
- The same test names show under `library::tests::release_store_contract::cases::` (core) and
  `tests::release_store_contract::cases::` (`ctxm-library-git`).

## Adding a case
1. Write it once, in `reads.rs` or `writes.rs`, opening with `catches:`. Build the library through `Side::…` only,
   assert on port types, and compare refusals as values; a refused write goes through `refused_leaving_all`.
2. A state no builder gives is a new `ContractSide` method, named in the port's terms. A trait method has no default
   body, so both sides must build it before either compiles.
3. Run `scripts/test.sh release_store_contract`: the case must pass on both sides. Break the rule in each side in turn
   (a mutation, not saved) to see the case fail there.

**Worked example:** `every_template_is_listed_at_once_as_it_is_listed_alone` came with `list_all_releases`: one case, no
new builder, and both sides answer for `coding`, `coding-extra`, `Coding` and a template never released.

## What stays out
- What only one side can hold stays in that side's own tests: a tag on a blob, a damaged tag file, a commit sharing
  digits with a blob (`crates/library-git/src/tests/all_releases.rs`, `pins.rs`); a write failing half way
  (`with_failing_write`, `release_writing.rs`).
- Logic on top of the port (`Releases`, `open_version`) is tested once, on the double (`release_listing.rs`).

## A new adapter, a new port
- A new adapter of this port adds its `release_store_contract.rs` with the three steps above. It adds no case.
- A new port gets a folder `crates/core/tests/contract/<port>/` with its own `ContractSide`, and a side module per
  implementation. Copy the three steps; keep the names `port`, `Side` and `cases`.

## What must not change
- A case never names a side: no `MemoryLibrary`, no `git2`, no `crate::` or `ctxm_core::` path in the case files.
- A case is never copied into a side, and never switched off for one side: a side that cannot pass has a defect, or the
  contract says too much.
- The double is never moved out of `cfg(test)` and never loaded with `#[path]`; only the case files are.
- `ContractSide` gets no default method bodies, as the port's traits get none.
