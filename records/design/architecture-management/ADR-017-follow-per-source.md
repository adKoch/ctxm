---
id: ADR-017
title: A template joins each source by link or by copy; the UI calls it "Follow source template changes"
status: accepted
date: 2026-10-31
deciders: adam koc (owner)
amends: ADR-003 (decisions 5 and 6, a template joined its sources one way)
---
## Context
ADR-003 lets a new template join others by link (it follows their updates) or by copy (it owns copies and records
`forked-from`). Compose (TSK-046) applies one choice to all sources. The owner wants the choice per source and named
by what it does, not by how it is stored (REQ-003 §1.4, §2.5).

## Decision
1. **Per source.** Each source of a composed template is followed (joined by link) or copied (joined by copy). One
   template may mix both. "Link" and "copy" stay the internal names, while the UI says "Follow source template
   changes".
2. **Order.** The new template's entries keep the order of its sources, as shown in Compose: a followed source is a
   `link` entry at its place, and a copied source's entries are at its place.
3. **Clashes are refused.** When a copied source and a followed source set the same variable, or the same fragment and
   target, composing is refused and the refusal names the clash. Nothing is written. Without a clash, ADR-003's
   override rule (own entries beat linked ones) can never change the result the order shows.
4. **Default off.** In the UI a source is copied when added, and the toggle follows it.
5. **Nothing old changes.** Templates made by 0.1 and 0.2 (all link or all copy) read and flatten as before.
   `forked-from` lists only the copied sources, in order.

## Consequences
- Composing checks a mixed request for clashes before writing. The preview shows the result before it is stored.
- The compose API takes a follow flag per source in place of one join choice. That is a breaking change of an
  internal API, used only by the bundled page.

## Owner's words
- "let's have copy/link be internal modes. On interaction let's have a flag of "Follow source template changes" with
  toggle on each source entry." (2026-10-31)
- Default: "Off". Clashes: "Refuse clashes": "If a copied and a followed source set the same variable or the same
  fragment and target, Compose refuses and names the clash." (2026-10-31)
