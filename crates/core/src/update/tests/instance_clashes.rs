//! Instance- and rendered-target-aware version-clash detection (REQ-014): two preset instances
//! pinned to different versions only warn on targets that actually collide after rendering.

use std::collections::BTreeMap;

use crate::apply::{plan_applying_to, ApplyRequest, Applying, PinnedApply};
use crate::history::tests::memory_files::MemoryProject;
use crate::history::tests::pin_support::version_pin;
use crate::history::tests::plan_clash_support::{builtins, project_of, read_groups};
use crate::history::AppliedTemplate;
use crate::library::tests::memory_library::MemoryLibrary;
use crate::library::tests::memory_store::MemoryStore;
use crate::library::{ClashEntry, LayerPin, Library, PlanClashes, Releases, TemplateName, Version};
use crate::status::project_versions;
use crate::update::UpdateTo;

const AGENT_DISTINCT_ONLY: &str = r#"
[template]
format = 2

[variables]
dir = ".agent"

[presets.claude]
dir = ".claude"

[presets.antigravity]
dir = ".antigravity"

[[entry]]
fragment = "agents.md"
target = "{{dir}}/AGENTS.md"
"#;

const AGENT_WITH_SHARED: &str = r#"
[template]
format = 2

[variables]
dir = ".agent"

[presets.claude]
dir = ".claude"

[presets.antigravity]
dir = ".antigravity"

[[entry]]
fragment = "agents.md"
target = "{{dir}}/AGENTS.md"

[[entry]]
fragment = "ignore.txt"
target = ".gitignore"
"#;

struct AgentLibrary {
    now: MemoryStore,
    past: MemoryLibrary,
}

impl AgentLibrary {
    fn new(manifest: &str) -> Self {
        let v1 = MemoryStore::default()
            .with_template("agent", manifest)
            .with_fragment_bytes("agents.md", b"v1 rules\n")
            .with_fragment_bytes("ignore.txt", b"v1 ignore\n");
        let v2 = MemoryStore::default()
            .with_template("agent", manifest)
            .with_fragment_bytes("agents.md", b"v2 rules\n")
            .with_fragment_bytes("ignore.txt", b"v2 ignore\n");
        let past = MemoryLibrary::new(v1)
            .with_release("agent", "1.0.0", 100)
            .with_commit(v2.clone())
            .with_release("agent", "1.1.0", 200);
        Self { now: v2, past }
    }

    fn library(&self) -> Library<'_> {
        Library {
            store: &self.now,
            releases: &self.past,
        }
    }

    fn release(&self, version_text: &str) -> crate::library::Release {
        let name = TemplateName::parse("agent").unwrap();
        let releases = Releases::of_template(&self.past, &name).unwrap();
        releases
            .find(&Version::parse(version_text).unwrap())
            .unwrap()
            .clone()
    }

    fn applied(&self, preset: &str, version_text: &str) -> AppliedTemplate {
        let commit = self.release(version_text).commit;
        AppliedTemplate {
            name: "agent".to_string(),
            source: "local".to_string(),
            pin: version_pin(version_text, &commit),
            presets: vec![preset.to_string()],
            values: BTreeMap::new(),
        }
    }
    fn apply_second(
        &self,
        project: &MemoryProject,
        (preset, version_text): (&str, &str),
    ) -> crate::update::UpdatePlan {
        let (values, project_builtins, commit) = (BTreeMap::new(), builtins(), self.past.commit());
        let request = ApplyRequest {
            template: "agent",
            source: "local",
            commit: &commit,
            values: &values,
            project: &project_builtins,
        };
        let pinned = PinnedApply {
            request,
            to: UpdateTo::Version(Version::parse(version_text).unwrap()),
            presets: vec![preset.to_string()],
            instance_values: BTreeMap::new(),
        };
        let Applying::Added(plan) = plan_applying_to(self.library(), project, &pinned).unwrap()
        else {
            panic!("second instance is added")
        };
        plan
    }
}

// catches: two preset instances of a format-2 template pinned to different versions rendering to
// distinct target paths falsely producing a version-clash warning on the raw `{{dir}}/AGENTS.md`
// path in apply/update plans or `project_versions`.
#[test]
fn two_preset_instances_at_different_pins_rendering_to_distinct_targets_do_not_clash() {
    let library = AgentLibrary::new(AGENT_DISTINCT_ONLY);
    let claude = library.applied("claude", "1.0.0");
    let antigravity = library.applied("antigravity", "1.1.0");
    let project = project_of(vec![claude.clone()]);

    let plan = library.apply_second(&project, ("antigravity", "1.1.0"));
    assert_eq!(plan.clashes(), &PlanClashes::Read(Vec::new()));

    let status = project_versions(library.library(), &[claude, antigravity]).unwrap();
    assert_eq!(status.clashes, Vec::new());
}

// catches: instance-aware clash detection suppressing a real collision when two preset instances
// pinned to different versions write the same rendered target (`.gitignore`), or warning on the
// distinct parameterized target (`{{dir}}/AGENTS.md`) alongside it.
#[test]
fn two_preset_instances_at_different_pins_still_clash_only_on_shared_rendered_targets() {
    let library = AgentLibrary::new(AGENT_WITH_SHARED);
    let claude = library.applied("claude", "1.0.0");
    let antigravity = library.applied("antigravity", "1.1.0");
    let project = project_of(vec![claude.clone()]);

    let plan = library.apply_second(&project, ("antigravity", "1.1.0"));
    let [group] = read_groups(plan.clashes()) else {
        panic!("expected one clash group: {:?}", plan.clashes())
    };
    assert_eq!(group.template, "agent");
    assert_eq!(group.replaced, LayerPin::Version(library.release("1.0.0")));
    assert_eq!(group.used, LayerPin::Version(library.release("1.1.0")));
    assert_eq!(
        group.entries,
        vec![ClashEntry {
            fragment: "ignore.txt".to_string(),
            target: ".gitignore".to_string(),
        }]
    );

    let status = project_versions(library.library(), &[claude, antigravity]).unwrap();
    assert_eq!(status.clashes, vec![group.clone()]);
}
