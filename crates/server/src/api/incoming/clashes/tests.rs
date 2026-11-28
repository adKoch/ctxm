use ctxm_core::library::{
    escaped, ClashEntry, ClashGroup, LayerPin, LibraryError, PlanClashes, Release, ReleaseTime,
    StoreError, Version,
};
use serde_json::{json, Value};

use super::Clashes;

const COMMIT: &str = "3f2c1a9e0b7d4c6f8a1e2b3c4d5e6f708192a3b4";

fn released(version: &str) -> LayerPin {
    LayerPin::Version(Release {
        version: Version::parse(version).expect("a version"),
        commit: COMMIT.to_string(),
        released_at: ReleaseTime::from_unix_seconds(100),
    })
}

/// One group of `template`, from `replaced` to version 3.0, writing `fragment` to `target`.
fn group(template: &str, replaced: LayerPin, (fragment, target): (&str, &str)) -> ClashGroup {
    ClashGroup {
        template: template.to_string(),
        replaced,
        used: released("3.0"),
        removed_by: None,
        entries: vec![ClashEntry {
            fragment: fragment.to_string(),
            target: target.to_string(),
        }],
    }
}

fn answered(clashes: &PlanClashes) -> Value {
    serde_json::to_value(Clashes::of(clashes)).expect("serialises")
}

/// catches: the reason the clashes were not read (the store's words, which name a path of the
/// machine) sent in the reply, or any field beside the fixed word.
#[test]
fn clashes_that_were_not_read_are_one_fixed_word_without_the_stores_error() {
    let failure = StoreError("cannot open /home/owner/library/.git: permission denied".to_string());

    let reply = answered(&PlanClashes::Unread(LibraryError::Store(failure)));

    assert_eq!(reply, json!({ "state": "unread" }));
}

/// catches: clashes that were read and found none answered as not read, or without their list,
/// so a client cannot tell "nothing clashes" from "not known".
#[test]
fn clashes_read_and_found_none_are_an_empty_list_never_the_unread_word() {
    assert_eq!(
        answered(&PlanClashes::Read(Vec::new())),
        json!({ "state": "read", "groups": [] })
    );
}

/// catches: a name or path from a library file sent in one form only, escaped twice or cut:
/// markup, a control character, a bidi override and 4 KB of text must each keep the exact text
/// in `raw` and the core's escaped form, once, in `shown`.
#[test]
fn hostile_names_and_paths_travel_as_labels_escaped_once_and_whole() {
    let template = "<img src=x onerror=alert(1)>\u{1b}[2J";
    let fragment = format!("notes\u{202e}dm.txt/{}", "a".repeat(4096));
    let target = "line\nbreak \"quoted\" & <b>";
    let clashes = PlanClashes::Read(vec![group(template, released("2.0"), (&fragment, target))]);

    let reply = answered(&clashes);

    let found = &reply["groups"][0];
    let entry = &found["entries"][0];
    for (label, text) in [
        (&found["template"], template),
        (&entry["fragment"], fragment.as_str()),
        (&entry["target"], target),
    ] {
        assert_eq!(label["raw"], text);
        assert_eq!(label["shown"], escaped(text));
        let shown = label["shown"].as_str().expect("text");
        assert!(!shown.contains(['\u{1b}', '\u{202e}', '\n']), "{shown}");
    }
}

/// catches: a pin named by another word than the core's, a version pin answered with its
/// release's commit beside the version, or a pin without version or commit given one.
#[test]
fn a_pin_is_the_cores_word_with_only_the_version_or_the_commit_it_stands_for() {
    let pins = [
        released("2.0"),
        LayerPin::Commit(COMMIT.to_string()),
        LayerPin::Now,
    ];
    let expected = [
        json!({ "kind": "version", "version": "2.0", "commit": null }),
        json!({ "kind": "commit", "version": null, "commit": COMMIT }),
        json!({ "kind": "now", "version": null, "commit": null }),
    ];
    for (pin, expected) in pins.into_iter().zip(expected) {
        let word = pin.name();
        let clashes = PlanClashes::Read(vec![group("coding", pin, ("a.md", "A.md"))]);

        let replaced = answered(&clashes)["groups"][0]["replaced"].clone();

        assert_eq!(replaced, expected);
        assert_eq!(replaced["kind"], word);
    }
}
