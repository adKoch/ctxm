//! Whether both sides replaced one array entry, each with something else (ADR-020 §5, amendment 1).
//! Entries have no identity but their value, so a replacement is found by place: a base entry a
//! side took out where it put entries the base did not have (a diff of the base and that side).

use std::ops::Range;

use crate::json::syntax::Node;

/// Some entry of `base` is replaced in `ours` and in `theirs`, and not the same way: neither
/// side's new entries are all among the other's. One side adding more next to the same
/// replacement (TSK-129) merges as a union; anything less certain stays a conflict.
pub(super) fn replaced_differently(base: &[Node], ours: &[Node], theirs: &[Node]) -> bool {
    let mine = replacements(base, ours);
    let new = replacements(base, theirs);
    mine.iter().zip(&new).any(|pair| match pair {
        (Some(mine), Some(new)) => !contained_in(mine, new) && !contained_in(new, mine),
        _ => false,
    })
}

/// For each entry of `base`, the entries new to the base that `side` put in its place, if any.
/// A hunk that only moves base entries replaces nothing.
fn replacements<'a>(base: &[Node], side: &'a [Node]) -> Vec<Option<Vec<&'a Node>>> {
    let mut replaced = vec![None; base.len()];
    for Hunk { taken, put } in hunks(base, side) {
        let new: Vec<&Node> = side[put]
            .iter()
            .filter(|entry| !base.iter().any(|known| known.same_value(entry)))
            .collect();
        if new.is_empty() {
            continue;
        }
        for index in taken {
            replaced[index] = Some(new.clone());
        }
    }
    replaced
}

/// Every entry of `part` has an equal value in `whole`.
fn contained_in(part: &[&Node], whole: &[&Node]) -> bool {
    part.iter()
        .all(|entry| whole.iter().any(|other| other.same_value(entry)))
}

/// One place where a side differs from the base: the base entries taken out and the side's
/// entries put there.
struct Hunk {
    taken: Range<usize>,
    put: Range<usize>,
}

/// The hunks of `side` against `base`, by a longest common subsequence of equal values. A common
/// start and end are left out first, so a long array with a few changes stays cheap.
fn hunks(base: &[Node], side: &[Node]) -> Vec<Hunk> {
    let same = |pair: &(&Node, &Node)| pair.0.same_value(pair.1);
    let start = base.iter().zip(side).take_while(same).count();
    let end = base[start..]
        .iter()
        .rev()
        .zip(side[start..].iter().rev())
        .take_while(same)
        .count();
    let middle = Middle {
        base: &base[start..base.len() - end],
        side: &side[start..side.len() - end],
    };
    let shift = |range: Range<usize>| range.start + start..range.end + start;
    middle
        .hunks()
        .into_iter()
        .map(|hunk| Hunk {
            taken: shift(hunk.taken),
            put: shift(hunk.put),
        })
        .collect()
}

/// The base and the side without their common start and end.
struct Middle<'a> {
    base: &'a [Node],
    side: &'a [Node],
}

impl Middle<'_> {
    /// Walks both, pairing equal entries where they meet and otherwise taking the step that
    /// keeps the longest common subsequence.
    fn hunks(&self) -> Vec<Hunk> {
        let common = self.common_lengths();
        let width = self.side.len() + 1;
        let (base, side) = (self.base, self.side);
        let mut hunks = Vec::new();
        let (mut i, mut j, mut from) = (0, 0, (0, 0));
        while i < base.len() || j < side.len() {
            if i < base.len() && j < side.len() && base[i].same_value(&side[j]) {
                hunks.extend(hunk(from, (i, j)));
                (i, j) = (i + 1, j + 1);
                from = (i, j);
            } else if j == side.len()
                || (i < base.len() && common[(i + 1) * width + j] >= common[i * width + j + 1])
            {
                i += 1;
            } else {
                j += 1;
            }
        }
        hunks.extend(hunk(from, (i, j)));
        hunks
    }

    /// At `i * (side length + 1) + j`: the length of the longest common subsequence of
    /// `base[i..]` and `side[j..]`.
    fn common_lengths(&self) -> Vec<usize> {
        let width = self.side.len() + 1;
        let mut common = vec![0usize; (self.base.len() + 1) * width];
        for i in (0..self.base.len()).rev() {
            for j in (0..self.side.len()).rev() {
                common[i * width + j] = if self.base[i].same_value(&self.side[j]) {
                    common[(i + 1) * width + j + 1] + 1
                } else {
                    common[(i + 1) * width + j].max(common[i * width + j + 1])
                };
            }
        }
        common
    }
}

/// The hunk between two places of the walk, if anything lies between them.
fn hunk(from: (usize, usize), to: (usize, usize)) -> Option<Hunk> {
    (from != to).then_some(Hunk {
        taken: from.0..to.0,
        put: from.1..to.1,
    })
}
