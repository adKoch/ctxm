use ctxm_core::{FormatHandler, JsonHandler, MergeOutcome};
use serde_json::Value as J;

#[derive(Clone, Debug, PartialEq)]
enum V { S(String), N(i64), A(Vec<V>), O(Vec<(String, V)>) }

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn r(&mut self, k: u64) -> u64 { self.n() % k }
}
const KEYS: [&str; 6] = ["a", "b", "c", "env", "permissions", "model"];
fn scalar(r: &mut R) -> V { if r.r(2) == 0 { V::N(r.r(4) as i64) } else { V::S(format!("s{}", r.r(5))) } }
fn val(r: &mut R, d: u32) -> V {
    match if d >= 2 { 0 } else { r.r(4) } {
        0 | 1 => scalar(r),
        2 => V::A((0..r.r(3)).map(|_| V::S(format!("t{}", r.r(4)))).collect()),
        _ => obj(r, d + 1),
    }
}
fn obj(r: &mut R, d: u32) -> V {
    let mut m: Vec<(String, V)> = vec![];
    for _ in 0..1 + r.r(3) { let k = KEYS[r.r(6) as usize].to_string(); if !m.iter().any(|(x, _)| *x == k) { m.push((k, val(r, d))); } }
    V::O(m)
}
fn mutate(v: &mut V, r: &mut R, d: u32) {
    if let V::O(m) = v {
        let op = r.r(5);
        if m.is_empty() || op == 0 { let k = KEYS[r.r(6) as usize].to_string(); if !m.iter().any(|(x, _)| *x == k) { m.push((k, val(r, d))); } return; }
        let i = r.r(m.len() as u64) as usize;
        match op {
            1 => { m.remove(i); }
            2 => { match &mut m[i].1 { V::O(_) => mutate(&mut m[i].1, r, d + 1), V::A(a) if !a.is_empty() && r.r(2) == 0 => replace_entry(a, r), _ => m[i].1 = val(r, d) } }
            3 => { if let V::A(a) = &mut m[i].1 { match r.r(3) { 0 if !a.is_empty() => { a.remove(0); }
                1 if !a.is_empty() => replace_entry(a, r),
                _ => a.push(V::S(format!("u{}", r.r(4)))) } } else { m[i].1 = scalar(r) } }
            _ => { if m.len() > 1 { let e = m.remove(i); m.push(e); } }
        }
    }
}
// ADR-020 amendment 1: replace one entry in place, so both sides often replace the same one
fn replace_entry(a: &mut [V], r: &mut R) { let j = r.r(a.len() as u64) as usize; a[j] = V::S(format!("u{}", r.r(3))); }
fn write(v: &V, r: &mut R, ind: &str, lvl: usize, out: &mut String) {
    match v {
        V::S(s) => out.push_str(&format!("\"{s}\"")),
        V::N(n) => out.push_str(&n.to_string()),
        V::A(_) | V::O(_) if lvl > 0 && r.r(3) == 0 => out.push_str(&compact(v)),
        V::A(a) => { if a.is_empty() { out.push_str("[]"); return; } out.push_str("[\n"); for (i, e) in a.iter().enumerate() { out.push_str(&ind.repeat(lvl + 1)); write(e, r, ind, lvl + 1, out); if i + 1 < a.len() { out.push(','); } out.push('\n'); } out.push_str(&ind.repeat(lvl)); out.push(']'); }
        V::O(m) => { if m.is_empty() { out.push_str("{}"); return; } out.push_str("{\n"); for (i, (k, e)) in m.iter().enumerate() { out.push_str(&ind.repeat(lvl + 1)); out.push_str(&format!("\"{k}\": ")); write(e, r, ind, lvl + 1, out); if i + 1 < m.len() { out.push(','); } out.push('\n'); } out.push_str(&ind.repeat(lvl)); out.push('}'); }
    }
}
fn compact(v: &V) -> String { serde_json::to_string(&to_j(v)).unwrap().replace(",", ", ").replace(":", ": ") }
fn to_j(v: &V) -> J { match v { V::S(s) => J::String(s.clone()), V::N(n) => J::from(*n), V::A(a) => J::Array(a.iter().map(to_j).collect()), V::O(m) => J::Object(m.iter().map(|(k, v)| (k.clone(), to_j(v))).collect()) } }
fn text(v: &V, r: &mut R, ind: &str) -> String { let mut s = String::new(); write(v, r, ind, 0, &mut s); s.push('\n'); s }

// reference 3-way; None = conflict
fn reff(b: Option<&J>, o: Option<&J>, t: Option<&J>) -> Result<Option<J>, ()> {
    let isobj = |x: Option<&J>| x.is_some_and(|x| x.is_object());
    let isarr = |x: Option<&J>| x.is_some_and(|x| x.is_array());
    if isobj(o) && isobj(t) && (b.is_none() || isobj(b)) {
        let e = serde_json::Map::new();
        let bm = b.and_then(|b| b.as_object()).unwrap_or(&e);
        let (om, tm) = (o.unwrap().as_object().unwrap(), t.unwrap().as_object().unwrap());
        let mut res = serde_json::Map::new();
        let mut keys: Vec<&String> = om.keys().chain(tm.keys()).chain(bm.keys()).collect(); keys.sort(); keys.dedup();
        for k in keys { if let Some(v) = reff(bm.get(k), om.get(k), tm.get(k))? { res.insert(k.clone(), v); } }
        return Ok(Some(J::Object(res)));
    }
    if isarr(o) && isarr(t) && (b.is_none() || isarr(b)) {
        let e = vec![]; let ba = b.and_then(|b| b.as_array()).unwrap_or(&e);
        let (oa, ta) = (o.unwrap().as_array().unwrap(), t.unwrap().as_array().unwrap());
        if replaced_differently(ba, oa, ta) { return Err(()); }
        let mut res: Vec<J> = oa.iter().filter(|x| !(ba.contains(x) && !ta.contains(x))).cloned().collect();
        let mut added: Vec<J> = vec![];
        for x in ta { if !ba.contains(x) && !oa.contains(x) && !added.contains(x) { added.push(x.clone()); } }
        res.extend(added);
        return Ok(Some(J::Array(res)));
    }
    if t == b || o == t { return Ok(o.cloned()); }
    if o == b { return Ok(t.cloned()); }
    Err(())
}

// ADR-020 amendment 1 (TSK-125, TSK-129): a base entry both sides replaced is a conflict unless one
// side's new entries are all among the other's. A replacement is found by place: per base entry,
// the entries new to the base that a side put where it took that entry out (an LCS diff).
fn replaced_differently(b: &[J], o: &[J], t: &[J]) -> bool {
    let (ro, rt) = (replacements(b, o), replacements(b, t));
    let within = |p: &Vec<J>, w: &Vec<J>| p.iter().all(|x| w.contains(x));
    let d = ro.iter().zip(&rt).any(|(x, y)| matches!((x, y), (Some(x), Some(y)) if !within(x, y) && !within(y, x)));
    if d { REPLACED.fetch_add(1, std::sync::atomic::Ordering::Relaxed); }
    d
}
static REPLACED: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
fn replacements(b: &[J], s: &[J]) -> Vec<Option<Vec<J>>> {
    let w = s.len() + 1;
    let mut l = vec![0usize; (b.len() + 1) * w];
    for i in (0..b.len()).rev() { for j in (0..s.len()).rev() {
        l[i * w + j] = if b[i] == s[j] { l[(i + 1) * w + j + 1] + 1 } else { l[(i + 1) * w + j].max(l[i * w + j + 1]) };
    } }
    let mut res = vec![None; b.len()];
    let (mut i, mut j, mut taken, mut put) = (0, 0, vec![], vec![]);
    let flush = |taken: &mut Vec<usize>, put: &mut Vec<J>, res: &mut Vec<Option<Vec<J>>>| {
        let new: Vec<J> = put.drain(..).filter(|x| !b.contains(x)).collect();
        for k in taken.drain(..) { if !new.is_empty() { res[k] = Some(new.clone()); } }
    };
    while i < b.len() || j < s.len() {
        if i < b.len() && j < s.len() && b[i] == s[j] { flush(&mut taken, &mut put, &mut res); i += 1; j += 1; }
        else if j == s.len() || (i < b.len() && l[(i + 1) * w + j] >= l[i * w + j + 1]) { taken.push(i); i += 1; }
        else { put.push(s[j].clone()); j += 1; }
    }
    flush(&mut taken, &mut put, &mut res);
    res
}

fn main() {
    let mut r = R(0x9E3779B97F4A7C15 ^ std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(1));
    let n: usize = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(50000);
    let h = JsonHandler::new();
    let (mut clean, mut conf, mut wrong, mut silent, mut whole, mut fbconf, mut badours) = (0, 0, 0, 0, 0, 0, 0);
    for i in 0..n {
        let b = obj(&mut r, 0);
        let mut o = b.clone(); for _ in 0..1 + r.r(3) { mutate(&mut o, &mut r, 0); }
        let mut t = b.clone(); for _ in 0..1 + r.r(3) { mutate(&mut t, &mut r, 0); }
        let inds = ["  ", "    ", "\t"];
        let (i1, i2, i3) = (inds[r.r(3) as usize], inds[r.r(3) as usize], inds[r.r(3) as usize]);
        let bs = text(&b, &mut r, i1); let os = text(&o, &mut r, i2); let ts = text(&t, &mut r, i3);
        let reference = reff(Some(&to_j(&b)), Some(&to_j(&o)), Some(&to_j(&t)));
        match h.merge(&bs, &os, &ts) {
            MergeOutcome::Clean(c) => { clean += 1;
                let got: J = match serde_json::from_str(&c) { Ok(j) => j, Err(_) => { wrong += 1; if wrong < 4 { eprintln!("INVALID CLEAN #{i}\n{bs}--\n{os}--\n{ts}--\n{c}"); } continue } };
                match reference { Ok(Some(v)) if v == got => {}, Ok(_) => { wrong += 1; if wrong < 4 { eprintln!("WRONG CLEAN #{i}\n{bs}--\n{os}--\n{ts}--\n{c}"); } }
                    Err(()) => { silent += 1; if silent < 4 { eprintln!("SILENT CLEAN #{i}\n{bs}--\n{os}--\n{ts}--\n{c}"); } } }
            }
            MergeOutcome::Conflicted(c) => { conf += 1;
                if c.starts_with("<<<<<<< ours\n") && c.contains(&format!("<<<<<<< ours\n{os}||||||| original\n{bs}=======\n{ts}>>>>>>> theirs\n")) && c.len() == 53 + os.len() + bs.len() + ts.len() { whole += 1; }
                else if let MergeOutcome::Conflicted(l) = ctxm_core::merge::merge_lines(&bs, &os, &ts) { if l == c { fbconf += 1;
                    // ours section must be ours
                    let mut ours_side = String::new(); let mut cur = None;
                    for line in c.split_inclusive('\n') { match line.trim_end() { "<<<<<<< ours" => cur = Some(0), "||||||| original" => cur = Some(1), "=======" => cur = Some(2), ">>>>>>> theirs" => cur = None, _ if cur.is_none_or(|x| x == 0) => ours_side.push_str(line), _ => {} } }
                    if ours_side != os { badours += 1; }
                } }
            }
        }
    }
    println!("n={n} clean={clean} conflicted={conf} wrong_clean={wrong} silent_clean={silent} whole_file={whole} fallback_conflicted={fbconf} fallback_ours_differs={badours} replaced_differently={}", REPLACED.load(std::sync::atomic::Ordering::Relaxed));
}
