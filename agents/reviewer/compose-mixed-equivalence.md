# Reviewing mixed compose (follow/copy per source, TSK-069)

- Copied entries are stored as `<new>/<fragment>`, so inside the new template they never share a flatten key with a
  followed source's entries; the clash refusal (ADR-017) is what keeps "own beats linked" from mattering, not the keys.
- Equivalence to "link every source" rests on: no copied/followed key or variable overlap, `seen` dedup in source
  order (first place wins position), settings taken from the joined flatten (later wins). Probe diamonds between two
  copied sources (shared base) and copied-across-followed overrides; both hold by construction.
- A shared template with no entries and no variables reached by both a copied and a followed source is not a clash.
