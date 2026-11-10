use ctxm_core::{FormatHandler, MergeOutcome, TomlHandler};
use toml::Value as T;

#[derive(Clone, Debug, PartialEq)]
enum V { S(String), N(i64), A(Vec<V>), O(Vec<(String, V)>), Aot(Vec<Vec<(String, V)>>) }

struct R(u64);
impl R {
    fn n(&mut self) -> u64 { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; self.0 }
    fn r(&mut self, k: u64) -> u64 { self.n() % k }
}
const KEYS: [&str; 6] = ["a", "b", "c", "env", "deps", "model"];
fn scalar(r: &mut R) -> V { if r.r(2) == 0 { V::N(r.r(4) as i64) } else { V::S(format!("s{}", r.r(5))) } }
fn flat(r: &mut R) -> Vec<(String, V)> {
    let mut m = vec![];
    for _ in 0..1 + r.r(2) { let k = KEYS[r.r(3) as usize].to_string(); if !m.iter().any(|(x, _): &(String, V)| *x == k) { m.push((k, scalar(r))); } }
    m
}
fn val(r: &mut R, d: u32) -> V {
    match if d >= 2 { r.r(3) } else { r.r(6) } {
        0 | 1 => scalar(r),
        2 => V::A((0..r.r(3)).map(|_| V::S(format!("t{}", r.r(4)))).collect()),
        3 => V::Aot((0..1 + r.r(2)).map(|_| flat(r)).collect()),
        _ => obj(r, d + 1),
    }
}
fn obj(r: &mut R, d: u32) -> V {
    let mut m: Vec<(String, V)> = vec![];
    for _ in 0..1 + r.r(4) { let k = KEYS[r.r(6) as usize].to_string(); if !m.iter().any(|(x, _)| *x == k) { m.push((k, val(r, d))); } }
    V::O(m)
}
fn mutate(v: &mut V, r: &mut R, d: u32) {
    if let V::O(m) = v {
        let op = r.r(6);
        if m.is_empty() || op == 0 { let k = KEYS[r.r(6) as usize].to_string(); if !m.iter().any(|(x, _)| *x == k) { m.push((k, val(r, d))); } return; }
        let i = r.r(m.len() as u64) as usize;
        match op {
            1 => { m.remove(i); }
            2 => { if let V::O(_) = m[i].1 { mutate(&mut m[i].1, r, d + 1) } else { m[i].1 = val(r, d) } }
            3 => { match &mut m[i].1 { V::A(a) => { if r.r(2) == 0 && !a.is_empty() { a.remove(0); } else { a.push(V::S(format!("u{}", r.r(4)))); } }
                V::Aot(a) => { if r.r(2) == 0 && a.len() > 1 { a.remove(0); } else { a.push(flat(r)); } }
                _ => m[i].1 = scalar(r) } }
            4 => { if let V::O(_) = m[i].1 { mutate(&mut m[i].1, r, d + 1) } else { m[i].1 = obj(r, d + 1) } }
            _ => { if m.len() > 1 { let e = m.remove(i); m.push(e); } }
        }
    }
}
fn inline(v: &V) -> String {
    match v {
        V::S(s) => format!("\"{s}\""),
        V::N(n) => n.to_string(),
        V::A(a) => format!("[{}]", a.iter().map(inline).collect::<Vec<_>>().join(", ")),
        V::O(m) => if m.is_empty() { "{}".into() } else { format!("{{ {} }}", m.iter().map(|(k, v)| format!("{k} = {}", inline(v))).collect::<Vec<_>>().join(", ")) },
        V::Aot(a) => format!("[{}]", a.iter().map(|t| inline(&V::O(t.clone()))).collect::<Vec<_>>().join(", ")),
    }
}
// writes table m at header path `path` (empty = root); `prefix` for dotted keys
fn write_table(m: &[(String, V)], r: &mut R, path: &str, out: &mut String) {
    let mut later: Vec<(String, V)> = vec![];
    let mut dotted: Vec<(String, V)> = vec![];
    for (k, v) in m {
        match v {
            V::O(_) if !path.is_empty() || true => {
                let c = r.r(4);
                if c == 0 { out.push_str(&format!("{k} = {}\n", inline(v))); }
                else if c == 1 && only_scalars(v) { dotted.push((k.clone(), v.clone())); }
                else { later.push((k.clone(), v.clone())); }
            }
            V::Aot(_) if r.r(3) != 0 => later.push((k.clone(), v.clone())),
            _ => out.push_str(&format!("{k} = {}\n", inline(v))),
        }
    }
    for (k, v) in dotted { if let V::O(sm) = v { for (sk, sv) in sm { out.push_str(&format!("{k}.{sk} = {}\n", inline(&sv))); } } }
    for (k, v) in later {
        let p = if path.is_empty() { k.clone() } else { format!("{path}.{k}") };
        match v {
            V::O(sm) => { if !out.is_empty() && r.r(2) == 0 { out.push('\n'); } out.push_str(&format!("[{p}]\n")); write_table(&sm, r, &p, out); }
            V::Aot(a) => for t in a { if !out.is_empty() && r.r(2) == 0 { out.push('\n'); } out.push_str(&format!("[[{p}]]\n")); write_table(&t, r, &p, out); },
            _ => unreachable!(),
        }
    }
}
fn only_scalars(v: &V) -> bool { if let V::O(m) = v { !m.is_empty() && m.iter().all(|(_, x)| matches!(x, V::S(_) | V::N(_))) } else { false } }
fn text(v: &V, r: &mut R, crlf: bool) -> String { let mut s = String::new(); if let V::O(m) = v { write_table(m, r, "", &mut s); } if crlf { s = s.replace('\n', "\r\n"); } s }

// reference 3-way; Err = conflict
fn reff(b: Option<&T>, o: Option<&T>, t: Option<&T>) -> Result<Option<T>, ()> {
    let istab = |x: Option<&T>| x.is_some_and(|x| x.is_table());
    if istab(o) && istab(t) && (b.is_none() || istab(b)) {
        let e = toml::map::Map::new();
        let bm = b.and_then(|b| b.as_table()).unwrap_or(&e);
        let (om, tm) = (o.unwrap().as_table().unwrap(), t.unwrap().as_table().unwrap());
        let mut res = toml::map::Map::new();
        let mut keys: Vec<&String> = om.keys().chain(tm.keys()).chain(bm.keys()).collect(); keys.sort(); keys.dedup();
        for k in keys { if let Some(v) = reff(bm.get(k), om.get(k), tm.get(k))? { res.insert(k.clone(), v); } }
        return Ok(Some(T::Table(res)));
    }
    if t == b || o == t { return Ok(o.cloned()); }
    if o == b { return Ok(t.cloned()); }
    Err(())
}

fn main() {
    if let Ok(dir) = std::env::var("VECTOR") {
        let rd = |f: &str| std::fs::read_to_string(format!("{dir}/{f}")).unwrap();
        println!("{:?}", ctxm_core::merge::merge_lines(&rd("base"), &rd("ours"), &rd("theirs")));
        println!("{:?}", TomlHandler::new().merge(&rd("base"), &rd("ours"), &rd("theirs")));
        return;
    }
    let mut r = R(0x9E3779B97F4A7C15 ^ std::env::args().nth(1).map(|s| s.parse().unwrap()).unwrap_or(1));
    let n: usize = std::env::args().nth(2).map(|s| s.parse().unwrap()).unwrap_or(50000);
    let h = TomlHandler::new();
    let (mut clean, mut conf, mut wrong, mut silent, mut invalid, mut whole, mut lines) = (0, 0, 0, 0, 0, 0, 0); let (mut wl, mut sl) = (0, 0); let mut best = usize::MAX;
    for i in 0..n {
        let b = obj(&mut r, 0);
        let mut o = b.clone(); for _ in 0..1 + r.r(3) { mutate(&mut o, &mut r, 0); }
        let mut t = b.clone(); for _ in 0..1 + r.r(3) { mutate(&mut t, &mut r, 0); }
        let crlf = r.r(5) == 0;
        let bs = text(&b, &mut r, crlf); let os = text(&o, &mut r, crlf); let ts = text(&t, &mut r, crlf);
        let (pb, po, pt) = (bs.parse::<T>(), os.parse::<T>(), ts.parse::<T>());
        let (Ok(pb), Ok(po), Ok(pt)) = (pb, po, pt) else { invalid += 1; if invalid < 3 { eprintln!("GEN INVALID\n{bs}--\n{os}--\n{ts}"); } continue };
        let reference = reff(Some(&pb), Some(&po), Some(&pt));
        let by_lines = ctxm_core::merge::merge_lines(&bs, &os, &ts);
        match h.merge(&bs, &os, &ts) {
            MergeOutcome::Clean(c) => { clean += 1; let via_lines = matches!(by_lines, MergeOutcome::Clean(ref l) if *l == c);
                let got: T = match c.parse() { Ok(j) => j, Err(_) => { wrong += 1; if wrong < 4 { eprintln!("INVALID CLEAN #{i}\n{bs}--\n{os}--\n{ts}--\n{c}"); } continue } };
                match reference { Ok(Some(v)) if v == got => {}, Ok(_) => { wrong += 1; if via_lines { wl += 1; } if wrong < 4 { eprintln!("WRONG CLEAN #{i}\n{bs}--\n{os}--\n{ts}--\n{c}"); } }
                    Err(()) => { silent += 1; if via_lines { sl += 1; let sz = bs.len() + os.len() + ts.len(); if sz < best { best = sz; eprintln!("SMALLEST SILENT VIA LINES #{i} size {sz}\n{bs:?}\n{os:?}\n{ts:?}\n{c:?}"); } } if silent < 4 { eprintln!("SILENT CLEAN #{i} (lines {})\n{bs}--\n{os}--\n{ts}--\n{c}", matches!(by_lines, MergeOutcome::Clean(ref l) if *l == c)); } } }
            }
            MergeOutcome::Conflicted(c) => { conf += 1;
                if matches!(by_lines, MergeOutcome::Conflicted(ref l) if *l == c) { lines += 1; }
                else if c.starts_with("<<<<<<< ours") && c.contains(&os) && c.contains(&ts) && c.contains("||||||| original") && c.len() >= os.len() + bs.len() + ts.len() + 53 { whole += 1; }
            }
        }
    }
    println!("n={n} clean={clean} conflicted={conf} wrong_clean={wrong} silent_clean={silent} gen_invalid={invalid} conflicted_as_lines={lines} whole_file={whole} wrong_via_lines={wl} silent_via_lines={sl}");
}
