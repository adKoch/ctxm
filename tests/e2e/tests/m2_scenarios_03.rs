//! Release 0.3 milestone 2, tester's scenarios (TSK-069, 070, 072, 076, 078) through a real
//! `ctxm serve` on a temporary library: mixed compose and later changes, clashes with nothing
//! written, one escaped form for a description at compose and at save, stale/unknown/symlinked
//! saves, byte-kept template.toml, guards on the new endpoints, `.git` names on every operation.

use std::fs;

use ctxm_core::library::Manifest;
use ctxm_e2e::apply_sandbox::{snapshot_of, ApplySandbox};
use ctxm_e2e::cli_sandbox::stdout_of;
use ctxm_e2e::server_sandbox::{encoded, Reply, Served};

fn json(text: &str) -> String {
    let mut out = String::from("\"");
    for c in text.chars() {
        match c {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' => out.push_str("\\n"),
            '\r' => out.push_str("\\r"),
            c if (c as u32) < 0x20 || c == '\u{202e}' || c == '\u{200b}' => {
                out.push_str(&format!("\\u{:04x}", c as u32))
            }
            c => out.push(c),
        }
    }
    out + "\""
}

fn lib() -> (ApplySandbox, Served) {
    let s = ApplySandbox::empty();
    s.template(
        "a",
        "[variables]\nva = \"1\"\n\n[[entry]]\nfragment = \"a/A.md\"\ntarget = \"A.md\"\n",
    );
    s.template(
        "b",
        "[variables]\nvb = \"1\"\n\n[[entry]]\nfragment = \"b/B.md\"\ntarget = \"B.md\"\n",
    );
    s.template("c", "[[entry]]\nfragment = \"c/C.md\"\ntarget = \"C.md\"\n");
    s.template(
        "base",
        "[variables]\nlang = \"rust\"\n\n[[entry]]\nfragment = \"base/X.md\"\ntarget = \"X.md\"\n",
    );
    s.template(
        "la",
        "[[entry]]\nlink = \"base\"\n\n[[entry]]\nfragment = \"la/L.md\"\ntarget = \"L.md\"\n",
    );
    s.template(
        "lb",
        "[[entry]]\nlink = \"base\"\n\n[[entry]]\nfragment = \"lb/M.md\"\ntarget = \"M.md\"\n",
    );
    for f in [
        "a/A.md",
        "b/B.md",
        "c/C.md",
        "base/X.md",
        "la/L.md",
        "lb/M.md",
    ] {
        s.fragment(f, format!("# {f}\n").as_bytes());
    }
    s.commit();
    let server = Served::start(&s);
    (s, server)
}

fn compose(
    server: &Served,
    name: &str,
    sources: &[(&str, bool)],
    description: Option<&str>,
) -> Reply {
    let src: Vec<String> = sources
        .iter()
        .map(|(t, f)| format!("{{\"template\":{},\"follow\":{f}}}", json(t)))
        .collect();
    let d = description
        .map(|d| format!(",\"description\":{}", json(d)))
        .unwrap_or_default();
    server.post(
        "/templates/compose",
        &format!(
            "{{\"name\":{},\"sources\":[{}]{d}}}",
            json(name),
            src.join(",")
        ),
    )
}

fn toml_of(s: &ApplySandbox, name: &str) -> String {
    fs::read_to_string(
        s.library
            .path()
            .join(format!("local/templates/{name}/template.toml")),
    )
    .expect("toml")
}

fn preview(server: &Served, name: &str) -> String {
    let r = server.get(&format!("/templates/preview?name={}", encoded(name)));
    assert_eq!(r.status, 200, "{}", r.text());
    r.text()
}

#[test]
fn mixed_compose_orders_links_and_copies_and_later_changes_reach_only_followed() {
    let (s, server) = lib();
    let r = compose(
        &server,
        "t",
        &[("a", true), ("b", false), ("c", true)],
        None,
    );
    assert_eq!(r.status, 201, "{}", r.text());
    let toml = toml_of(&s, "t");
    let (la, cb, lc) = (
        toml.find("link = \"a\"").expect("a"),
        toml.find("t/b/B.md").expect("b copy"),
        toml.find("link = \"c\"").expect("c"),
    );
    assert!(la < cb && cb < lc, "{toml}");
    let m = Manifest::parse("t", &toml).unwrap();
    assert_eq!(m.forked_from.len(), 1, "{toml}");
    assert!(m.forked_from[0].starts_with("b@"), "{toml}");
    assert!(!toml.contains("a@") && !toml.contains("c@"), "{toml}");
    assert!(s.library.status_lines().is_empty());
    // later change in a (new entry) and b (new entry, new variable)
    s.template("a", "[variables]\nva = \"2\"\n\n[[entry]]\nfragment = \"a/A.md\"\ntarget = \"A.md\"\n\n[[entry]]\nfragment = \"a/A2.md\"\ntarget = \"A2.md\"\n");
    s.fragment("a/A2.md", b"two\n");
    s.template("b", "[[entry]]\nfragment = \"b/B.md\"\ntarget = \"B.md\"\n\n[[entry]]\nfragment = \"b/B2.md\"\ntarget = \"B2.md\"\n");
    s.fragment("b/B2.md", b"two\n");
    s.fragment("b/B.md", b"changed\n");
    s.commit();
    let p = preview(&server, "t");
    assert!(p.contains("A2.md"), "followed change visible: {p}");
    assert!(!p.contains("B2.md"), "copied change must not: {p}");
    assert!(p.contains("\"va\"") && p.contains("\"2\""), "{p}");
    assert!(p.contains("vb"), "copied var kept: {p}");
    let order = (
        p.find("A.md").unwrap(),
        p.find("B.md").unwrap(),
        p.find("C.md").unwrap(),
    );
    assert!(order.0 < order.1 && order.1 < order.2, "{p}");
}

#[test]
fn all_followed_equals_link_and_all_copied_equals_copy() {
    let (s, server) = lib();
    assert_eq!(
        compose(&server, "lk", &[("a", true), ("b", true)], None).status,
        201
    );
    assert_eq!(
        compose(&server, "cp", &[("a", false), ("b", false)], None).status,
        201
    );
    let lk = toml_of(&s, "lk");
    assert!(
        lk.contains("link = \"a\"") && lk.contains("link = \"b\"") && !lk.contains("fragment"),
        "{lk}"
    );
    let cp = toml_of(&s, "cp");
    assert!(!cp.contains("link ="), "{cp}");
    let sh = stdout_of(&s.run(&["--porcelain", "show", "cp"]));
    assert!(sh.contains("cp/a/A.md") && sh.contains("cp/b/B.md"), "{sh}");
}

#[test]
fn clashes_are_refused_and_name_both_sources_and_write_nothing() {
    let (s, server) = lib();
    s.template("setlang", "[variables]\nlang = \"go\"\n");
    s.commit();
    let before = snapshot_of(s.library.path());
    let n = s.library.commit_count();
    // variable
    let r = compose(&server, "x", &[("base", true), ("setlang", false)], None);
    assert_eq!(r.status, 409, "{}", r.text());
    assert!(
        r.text().contains("variable-clash") && r.text().contains("lang"),
        "{}",
        r.text()
    );
    assert!(
        r.text().contains("base") && r.text().contains("setlang"),
        "{}",
        r.text()
    );
    // fragment+target through a diamond: la follows base, lb copied also brings base's X.md
    let r = compose(&server, "y", &[("la", true), ("lb", false)], None);
    assert_eq!(r.status, 409, "{}", r.text());
    assert!(r.text().contains("clash"), "{}", r.text());
    assert!(
        r.text().contains("base/X.md") && r.text().contains("la") && r.text().contains("lb"),
        "{}",
        r.text()
    );
    // reversed order is also a clash
    let r = compose(&server, "y", &[("lb", false), ("la", true)], None);
    assert_eq!(r.status, 409, "{}", r.text());
    // both copied or both followed through the diamond is fine
    assert_eq!(
        compose(&server, "ok1", &[("la", true), ("lb", true)], None).status,
        201
    );
    assert_eq!(
        compose(&server, "ok2", &[("la", false), ("lb", false)], None).status,
        201
    );
    assert_eq!(s.library.commit_count(), n + 2);
    let _ = before;
    // refused ones left nothing
    assert!(!s.library.path().join("local/templates/x").exists());
    assert!(!s.library.path().join("local/templates/y").exists());
    assert!(s.library.status_lines().is_empty());
}

const HOSTILE: &str = "# T\r\nquote \" and \"\"\" triple\\n back\\ slash\n\nrlo \u{202e}x zw \u{200b}y tab\t nul-free\n\"";

#[test]
fn a_description_is_stored_the_same_at_compose_and_at_save_and_reads_back() {
    let (s, server) = lib();
    for (i, d) in [
        HOSTILE,
        "one",
        "a\nb\n",
        "ends with quote\"",
        "\"\"\"",
        "é 😀 \\",
    ]
    .into_iter()
    .enumerate()
    {
        let name = format!("c{i}");
        let r = compose(&server, &name, &[("a", true)], Some(d));
        assert_eq!(r.status, 201, "{}", r.text());
        let stored = toml_of(&s, &name);
        let m = Manifest::parse(&name, &stored).unwrap();
        assert_eq!(m.description.as_deref(), Some(d), "{stored}");
        assert!(
            !stored.contains('\u{202e}') && !stored.contains('\u{200b}'),
            "raw hidden char in file: {stored:?}"
        );
        // another template, saved
        s.template(
            &format!("s{i}"),
            "[template]\ndescription = \"old\"\n\n[[entry]]\nlink = \"a\"\n",
        );
        s.commit();
        let sn = format!("s{i}");
        let body = format!(
            "{{\"name\":{},\"readAt\":{},\"description\":{}}}",
            json(&sn),
            json(&s.library.head()),
            json(d)
        );
        let r = server.post("/templates/description", &body);
        assert_eq!(r.status, 200, "{}", r.text());
        let saved = toml_of(&s, &sn);
        let line = |t: &str| {
            t.split_once("description = ")
                .unwrap()
                .1
                .split("\n\n")
                .next()
                .unwrap()
                .to_string()
        };
        let first = line(&stored);
        let second = line(&saved);
        assert_eq!(
            first, second,
            "different escaped form for {d:?}\ncompose:\n{stored}\nsave:\n{saved}"
        );
        let read = server.get(&format!("/templates/detail?name={}", encoded(&sn)));
        assert!(read.text().contains("description"), "{}", read.text());
    }
}

#[test]
fn stale_unknown_symlinked_and_kept_bytes() {
    let (s, server) = lib();
    let rich = "# comment\r\n[template]\r\n# c2\r\ndescription   =   'old'   # trailing\r\nforked-from = []\r\n\r\n[variables]\r\nk = 'v'  # kv\r\n\r\n[[entry]]\r\nlink = \"a\"\r\n";
    s.template("rich", rich);
    s.library
        .symlink("local/templates/ln/template.toml", "../a/template.toml");
    s.commit();
    let at = s.library.head();
    let save = |name: &str, at: &str, d: &str| {
        server.post(
            "/templates/description",
            &format!(
                "{{\"name\":{},\"readAt\":{},\"description\":{}}}",
                json(name),
                json(at),
                json(d)
            ),
        )
    };
    // symlinked
    let before = snapshot_of(s.library.path());
    let n = s.library.commit_count();
    let r = save("ln", &at, "x");
    assert_eq!(r.status, 404, "{}", r.text());
    assert!(r.text().contains("template-not-found"));
    let r = save("nosuch", &at, "x");
    assert_eq!(r.status, 404, "{}", r.text());
    assert_eq!(snapshot_of(s.library.path()), before);
    // byte keeping
    let r = save("rich", &at, "line1\nline2");
    assert_eq!(r.status, 200, "{}", r.text());
    assert_eq!(s.library.commit_count(), n + 1);
    let now = toml_of(&s, "rich");
    let rest_old = rich.replace("'old'", "");
    let rest_new = now
        .split_once("\"\"\"")
        .map(|(a, b)| format!("{a}{}", b.split_once("\"\"\"").unwrap().1))
        .unwrap();
    assert_eq!(rest_new, rest_old, "other bytes changed:\n{now:?}");
    assert!(s.library.status_lines().is_empty());
    // only that file changed in the commit
    let repo = s.library.repository();
    let head = repo.head().unwrap().peel_to_commit().unwrap();
    let diff = repo
        .diff_tree_to_tree(
            Some(&head.parent(0).unwrap().tree().unwrap()),
            Some(&head.tree().unwrap()),
            None,
        )
        .unwrap();
    assert_eq!(diff.deltas().count(), 1);
    // stale: read at `at`, library moved
    let before = snapshot_of(s.library.path());
    let r = save("rich", &at, "again");
    assert_eq!(r.status, 409, "{}", r.text());
    assert!(r.text().contains("library-changed"), "{}", r.text());
    assert_eq!(snapshot_of(s.library.path()), before);
    // invalid texts
    let head = s.library.head();
    for bad in ["null", "\"\\ud800\"", "5"] {
        let r = server.post(
            "/templates/description",
            &format!(
                "{{\"name\":\"rich\",\"readAt\":{},\"description\":{bad}}}",
                json(&head)
            ),
        );
        assert_eq!(r.status, 400, "{bad}: {}", r.text());
    }
    assert_eq!(snapshot_of(s.library.path()), before);
}

#[test]
fn cli_reads_multiline_descriptions() {
    let (s, server) = lib();
    compose(
        &server,
        "ml",
        &[("a", true)],
        Some("# H\n\nline \"q\"\nlast"),
    );
    for args in [
        vec!["templates"],
        vec!["show", "ml"],
        vec!["--porcelain", "templates"],
        vec!["--porcelain", "show", "ml"],
    ] {
        let o = s.run(&args);
        assert!(
            o.status.success(),
            "{args:?}: {}",
            String::from_utf8_lossy(&o.stderr)
        );
    }
    assert!(stdout_of(&s.run(&["templates"])).contains("ml"));
}

#[test]
fn git_names_are_invalid_on_every_template_operation() {
    let (s, server) = lib();
    let before = snapshot_of(s.library.path());
    let at = s.library.head();
    for name in ["a/.git", ".GIT/x", "../x", "x/.Git/y", ".git"] {
        let q = encoded(name);
        for op in ["/templates/detail", "/templates/preview"] {
            let r = server.get(&format!("{op}?name={q}"));
            assert_eq!(r.status, 400, "{op} {name}: {}", r.text());
            assert!(
                r.text().contains("invalid-name"),
                "{op} {name}: {}",
                r.text()
            );
        }
        let r = compose(&server, name, &[("a", true)], None);
        assert_eq!(
            (r.status, r.text().contains("invalid-name")),
            (400, true),
            "compose {name}: {}",
            r.text()
        );
        let r = server.post(
            "/templates/description",
            &format!(
                "{{\"name\":{},\"readAt\":{},\"description\":\"x\"}}",
                json(name),
                json(&at)
            ),
        );
        assert_eq!(
            (r.status, r.text().contains("invalid-name")),
            (400, true),
            "describe {name}: {}",
            r.text()
        );
    }
    assert_eq!(snapshot_of(s.library.path()), before);
}

#[test]
fn the_guards_hold_on_the_new_endpoints() {
    let (s, server) = lib();
    let before = snapshot_of(s.library.path());
    let at = s.library.head();
    let compose_body = r#"{"name":"g","sources":[{"template":"a","follow":true}]}"#.to_string();
    let desc_body = format!(r#"{{"name":"a","readAt":"{at}","description":"x"}}"#);
    for (path, body) in [
        ("/api/v1/templates/compose", &compose_body),
        ("/api/v1/templates/description", &desc_body),
    ] {
        let base = || server.request("POST", path).json(body);
        let port = server.port;
        assert_eq!(
            base().without("Authorization").send(port).status,
            401,
            "no token {path}"
        );
        assert_eq!(
            base()
                .header("Authorization", "Bearer 00")
                .send(port)
                .status,
            401,
            "bad token {path}"
        );
        assert_eq!(
            base()
                .header("Origin", "http://evil.example")
                .send(port)
                .status,
            403,
            "origin {path}"
        );
        assert_eq!(
            base().header("Host", "evil.example").send(port).status,
            403,
            "host {path}"
        );
        for m in ["GET", "PUT", "DELETE", "PATCH"] {
            let r = server.request(m, path).json(body).send(port);
            assert!(
                r.status >= 400 && r.status < 500,
                "{m} {path}: {}",
                r.status
            );
        }
        let r = server
            .request("POST", path)
            .body("text/plain", body.as_bytes())
            .send(port);
        assert_eq!(r.status, 415, "{path}");
    }
    assert_eq!(snapshot_of(s.library.path()), before);
}
