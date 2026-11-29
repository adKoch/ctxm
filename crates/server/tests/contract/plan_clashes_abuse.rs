//! Hostile library files against the plan replies' clash warning (network-security rules 13
//! and 14; plan item 4R's abuse cases): a clash names its template, fragment and target, which a
//! library file chooses. Markup, quotes, an invisible space and 4 KB of path reach the reply as
//! labels, escaped once; a control or bidi character never reaches a plan; a denylisted target
//! is named by its path alone. Nothing is ever written.

use ctxm_core::library::escaped;
use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::draft_sandbox::follow_the_library;
use ctxm_e2e::server_sandbox::Served;
use serde_json::Value;

use super::clash_support::{
    answered, asked, porcelain_clash, side_by_side, status_clashes, Clashing, CODING, CONTENT_MARK,
    GODOT, PLAN_REPLIES, PYTHON,
};
use super::oracle::contract;

/// The one group of a plan reply for the sandbox's project.
fn only_group(server: &Served, sandbox: &ApplySandbox, reply: (&str, &str)) -> Value {
    let clashes = answered(server, sandbox, reply)["clashes"].clone();
    let groups = clashes["groups"].as_array().expect("the clashes were read");
    assert_eq!(groups.len(), 1, "{reply:?}: {clashes}");
    groups[0].clone()
}

/// Both replies name `clashing`'s template, fragment and target as labels: the text as written
/// in `raw`, the core's escaped form in `shown`.
fn assert_labelled(server: &Served, sandbox: &ApplySandbox, clashing: &Clashing) {
    for reply in PLAN_REPLIES {
        let group = only_group(server, sandbox, reply);
        let entry = &group["entries"][0];
        let labels = [
            (&group["template"], clashing.template),
            (&entry["fragment"], clashing.fragment),
            (&entry["target"], clashing.target),
        ];
        for (label, written) in labels {
            assert_eq!(label["raw"], written, "{reply:?}");
            assert_eq!(label["shown"], escaped(written), "{reply:?}");
        }
    }
}

/// catches: a name from a library file put into a plan reply in one form only, or escaped
/// twice: markup, quotes and a no-break space must be shown exactly as the CLI prints them.
#[test]
fn markup_quotes_and_an_invisible_space_in_a_clash_are_labels_escaped_as_the_cli_escapes() {
    let hostile = Clashing {
        template: "co<b>ding</b>&\"q\"",
        fragment: "a<script>alert(1)</script>/n\u{a0}.md",
        target: "<img src=x onerror=alert(1)>.md",
    };
    let sandbox = side_by_side(&hostile);
    let server = Served::start(&sandbox);

    assert_labelled(&server, &sandbox, &hostile);

    let printed = status_clashes(&sandbox);
    for reply in PLAN_REPLIES {
        let group = only_group(&server, &sandbox, reply);
        assert_eq!(vec![porcelain_clash(&group)], printed, "{reply:?}");
        let shown = group["template"]["shown"].as_str().unwrap();
        assert_ne!(shown, hostile.template, "the quotes are escaped");
    }
}

/// The sizes the test sends: just over 4000 bytes of target and 3600 of fragment path. A path may have
/// 4096 bytes and a target is written twice (under the project and under `.ctxm/`), so about 70
/// bytes are left for the sandbox's own prefix; a temporary folder with a longer name fails this test
/// for that reason, not the server's.
const TARGET_BYTES: usize = 4000;
const FRAGMENT_BYTES: usize = 3600;

/// A path of directories of 200 bytes each and a file name, just over `bytes` long.
fn path_over(bytes: usize, file: &str) -> String {
    let directories = bytes / 201 + 1;
    format!("{}/{file}", vec!["d".repeat(200); directories].join("/"))
}

/// catches: a long path cut, refused or breaking the reply: a target over 4000 bytes and a
/// fragment path over 3600 reach both replies whole.
#[test]
fn four_kilobytes_of_path_in_a_clash_reach_both_replies_whole() {
    let target = path_over(TARGET_BYTES, "t.md");
    let fragment = path_over(FRAGMENT_BYTES, "f.md");
    assert!(target.len() > TARGET_BYTES && fragment.len() > FRAGMENT_BYTES);
    let long = Clashing {
        template: "coding",
        fragment: &fragment,
        target: &target,
    };
    let sandbox = side_by_side(&long);
    let server = Served::start(&sandbox);

    assert_labelled(&server, &sandbox, &long);
}

/// catches: a bidi override in a clashing entry's path reaching a plan reply, or a page, raw:
/// the core refuses the entry before any plan, the refusal shows the path escaped, and nothing
/// is written.
#[test]
fn a_bidi_override_in_a_clashing_path_is_refused_before_any_plan_and_shown_escaped() {
    let sandbox = side_by_side(&CODING);
    follow_the_library(&sandbox, PYTHON);
    let target = "co\u{202e}gnid.md";
    let manifest = format!("[[entry]]\nfragment = \"coding/notes.md\"\ntarget = \"{target}\"\n");
    sandbox.template(GODOT, &manifest);
    sandbox.template(PYTHON, &manifest);
    sandbox.commit();
    let server = Served::start(&sandbox);

    for (path, operation) in PLAN_REPLIES {
        let reply = asked(&server, &sandbox, path);

        assert_eq!(reply.status, 422, "{path}: {}", reply.text());
        let refused = contract().check(operation, &reply);
        assert_eq!(refused["error"], "plan-refused", "{path}");
        assert!(!reply.text().contains('\u{202e}'), "{path}");
        let message = refused["message"].as_str().unwrap();
        assert!(message.contains(&escaped(target)), "{path}: {message}");
    }
}

/// catches: a fragment's content reaching the page through the clash warning when its target is
/// denylisted (`.env`): the clash names the two paths and the file is withheld, in both replies.
#[test]
fn a_clash_on_a_denylisted_target_names_the_path_and_never_the_content() {
    let secrets = Clashing {
        template: "secrets",
        fragment: "secrets/.env",
        target: ".env",
    };
    let sandbox = side_by_side(&secrets);
    write_into_env_too(&sandbox);
    let server = Served::start(&sandbox);

    for reply in PLAN_REPLIES {
        let group = only_group(&server, &sandbox, reply);
        assert_eq!(group["entries"][0]["target"]["raw"], ".env", "{reply:?}");

        let text = asked(&server, &sandbox, reply.0).text();
        assert!(text.contains("\"withheld\":true"), "{reply:?}: {text}");
        assert!(!text.contains(CONTENT_MARK), "{reply:?}: {text}");
    }
    let elsewhere = side_by_side(&CODING);
    let shown_elsewhere = asked(&Served::start(&elsewhere), &elsewhere, PLAN_REPLIES[1].0).text();
    assert!(
        shown_elsewhere.contains(CONTENT_MARK),
        "a target that is not denylisted shows the content the mark stands for"
    );
}

/// `godot` gains an entry of its own for `.env` in the library, so the project's update has a
/// change of `.env` to show: a diff the reply must withhold.
fn write_into_env_too(sandbox: &ApplySandbox) {
    let manifest = "[[entry]]\nlink = \"secrets@3.0\"\n\n\
                    [[entry]]\nfragment = \"godot/.env\"\ntarget = \".env\"\n";
    sandbox.template(GODOT, manifest);
    sandbox.fragment("godot/.env", format!("{CONTENT_MARK}godot\n").as_bytes());
    sandbox.commit();
}
