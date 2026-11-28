//! A library whose `coding` was released at 2.0 and 3.0, each with a `template.toml` of its own,
//! and changed since: what a read at each version must tell apart. `extra` is released at 1.0,
//! the version 3.0 links.

use ctxm_e2e::apply_sandbox::ApplySandbox;
use ctxm_e2e::release_tags::{release, ReleaseTag};
use ctxm_e2e::server_sandbox::Served;
use serde_json::Value;

use super::oracle::contract;

/// What each state of `coding` says of itself in its description.
pub const STATES: [&str; 3] = ["Coding 2.0", "Coding 3.0", "Coding now"];

/// `coding` and `extra` released, `coding` changed after 3.0, and the server on them.
pub struct Versioned {
    pub sandbox: ApplySandbox,
    pub server: Served,
    /// The commits of `coding@2.0` and `coding@3.0`.
    pub released: [String; 2],
}

pub fn versioned() -> Versioned {
    let sandbox = ApplySandbox::empty();
    sandbox.fragment("coding/RULE.md", b"# Rule\n");
    sandbox.fragment("extra/EXTRA.md", b"# Extra\n");
    sandbox.template("extra", &fragment_entry("extra/EXTRA.md", "EXTRA.md"));
    let two = commit_coding(&sandbox, STATES[0], "");
    release_at(&sandbox, &two, ("extra", "1.0"), 100);
    release_at(&sandbox, &two, ("coding", "2.0"), 100);
    let three = commit_coding(&sandbox, STATES[1], "[[entry]]\nlink = \"extra@1.0\"\n\n");
    release_at(&sandbox, &three, ("coding", "3.0"), 200);
    commit_coding(&sandbox, STATES[2], "");
    let server = Served::start(&sandbox);
    Versioned {
        sandbox,
        server,
        released: [two, three],
    }
}

fn commit_coding(sandbox: &ApplySandbox, description: &str, links: &str) -> String {
    let entry = fragment_entry("coding/RULE.md", "RULE.md");
    let manifest = format!("[template]\ndescription = \"{description}\"\n\n{links}{entry}");
    sandbox.template("coding", &manifest);
    sandbox.commit()
}

fn fragment_entry(fragment: &str, target: &str) -> String {
    format!("[[entry]]\nfragment = \"{fragment}\"\ntarget = \"{target}\"\n")
}

fn release_at(sandbox: &ApplySandbox, commit: &str, (template, version): (&str, &str), time: i64) {
    release(
        &sandbox.library,
        &ReleaseTag::on(commit, template, version).at(time),
    );
}

impl Versioned {
    /// `GET <target>`, which must be answered: its body, checked against what `operation` promises.
    pub fn read(&self, operation: &str, target: &str) -> Value {
        let reply = self.server.get(target);
        assert_eq!(reply.status, 200, "{target}: {}", reply.text());
        contract().check(operation, &reply)
    }

    /// `GET <target>`, which must be refused with `status`: its body, checked against what
    /// `operation` promises.
    pub fn refused(&self, operation: &str, target: &str, status: u16) -> Value {
        let reply = self.server.get(target);
        assert_eq!(reply.status, status, "{target}: {}", reply.text());
        contract().check(operation, &reply)
    }

    /// Whether `text` names what the library holds and a request did not: a release's commit or
    /// the library's path.
    pub fn leaks_into(&self, text: &str) -> bool {
        let path = self.sandbox.library.path().to_string_lossy();
        let commits = self.released.iter();
        text.contains(path.as_ref())
            || commits
                .into_iter()
                .any(|commit| text.contains(commit.as_str()))
    }
}
