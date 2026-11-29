//! Test support: a library where `coding` was released at 2.0 and at 3.0, for any core test of
//! two versions side by side. Both versions write `coding/rule.md` to `RULE.md`, each with its
//! own bytes; 2.0 also writes `OLD.md`, 3.0 `NEW.md` and links `extra` without a version. Now
//! `python` links `coding@2.0` and `godot` links `coding@3.0`. `python` was released at 1.0
//! linking `coding@2.0`, at 1.1 linking `coding@3.0`, and at 1.2 linking `coding@2.0` again.

use super::memory_library::MemoryLibrary;
use super::memory_store::MemoryStore;
use super::version_support::version;
use crate::library::{
    LayerPin, Library, ReadFrom, Release, Releases, TemplateName, TemplateReference,
};

const CODING_2: &str = "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n\
     [[entry]]\nfragment = \"coding/old.md\"\ntarget = \"OLD.md\"\n";

const CODING_3: &str = "[[entry]]\nfragment = \"coding/rule.md\"\ntarget = \"RULE.md\"\n\
     [[entry]]\nfragment = \"coding/new.md\"\ntarget = \"NEW.md\"\n\
     [[entry]]\nlink = \"extra\"\n";

const EXTRA: &str = "[[entry]]\nfragment = \"extra/rule.md\"\ntarget = \"EXTRA.md\"\n";

pub struct TwoVersions {
    pub now: MemoryStore,
    pub past: MemoryLibrary,
    /// The second the latest release was made at.
    second: i64,
}

impl TwoVersions {
    pub fn new() -> Self {
        let now = at_coding_3()
            .with_template("python", &linking(&["coding@2.0"]))
            .with_template("godot", &linking(&["coding@3.0"]));
        let past = MemoryLibrary::new(at_coding_2())
            .with_release("coding", "2.0", 100)
            .with_release("python", "1.0", 110)
            .with_commit(at_coding_3().with_template("python", &linking(&["coding@3.0"])))
            .with_release("coding", "3.0", 200)
            .with_release("python", "1.1", 210)
            .with_commit(now.clone())
            .with_release("python", "1.2", 300);
        Self {
            now,
            past,
            second: 300,
        }
    }

    /// The same library with one more template now, which no release holds.
    pub fn with_template(self, name: &str, text: &str) -> Self {
        let now = self.now.with_template(name, text);
        Self { now, ..self }
    }

    /// The same library with `template` released at `version_text`, holding `text`, on a commit
    /// after every other, its other templates as they are now; the library now is unchanged.
    pub fn with_release_of(self, template: &str, text: &str, version_text: &str) -> Self {
        let commit = self.now.clone().with_template(template, text);
        let second = self.second + 1;
        let past = self.past.with_commit(commit);
        Self {
            past: past.with_release(template, version_text, second),
            second,
            ..self
        }
    }

    /// The library as an entry point hands it to the core: its content now and its releases.
    pub fn library(&self) -> Library<'_> {
        Library {
            store: &self.now,
            releases: &self.past,
        }
    }

    /// The release of `template` at `version_text`.
    pub fn release(&self, template: &str, version_text: &str) -> Release {
        let name = TemplateName::parse(template).unwrap();
        let releases = Releases::of_template(&self.past, &name).unwrap();
        releases.find(&version(version_text)).unwrap().clone()
    }

    /// The pin a clash names for `template` at `version_text`.
    pub fn pin(&self, template: &str, version_text: &str) -> LayerPin {
        LayerPin::Version(self.release(template, version_text))
    }

    /// Where the entries of `coding` at `version_text` are read.
    pub fn coding_at(&self, version_text: &str) -> ReadFrom {
        ReadFrom::Release {
            reference: TemplateReference::parse(&format!("coding@{version_text}")).unwrap(),
            release: self.release("coding", version_text),
        }
    }
}

/// A `template.toml` holding only links, in order.
pub fn linking(references: &[&str]) -> String {
    let link = |reference: &&str| format!("[[entry]]\nlink = \"{reference}\"\n");
    references.iter().map(link).collect()
}

fn at_coding_2() -> MemoryStore {
    MemoryStore::default()
        .with_template("coding", CODING_2)
        .with_template("python", &linking(&["coding@2.0"]))
        .with_fragment_bytes("coding/rule.md", b"Rule at 2.0.\n")
        .with_fragment_bytes("coding/old.md", b"Old.\n")
}

fn at_coding_3() -> MemoryStore {
    MemoryStore::default()
        .with_template("coding", CODING_3)
        .with_template("extra", EXTRA)
        .with_fragment_bytes("coding/rule.md", b"Rule at 3.0.\n")
        .with_fragment_bytes("coding/new.md", b"New.\n")
        .with_fragment_bytes("extra/rule.md", b"Extra.\n")
}

/// Template names as `flatten_list` and `clashes` take them.
pub fn names(templates: &[&str]) -> Vec<String> {
    templates.iter().map(ToString::to_string).collect()
}
