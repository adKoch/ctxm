//! A release whose tag the library cannot hold is refused before anything is written: a name
//! git's rules for a tag refuse, a version the template has in any form a tag takes, and a name
//! beside another tag (REQ-010 §3; 3E's `UnusableName`; `.claude/rules/network-security.md`
//! rules 3, 13 and 14).

use ctxm_core::library::{NameRefusal, ReleaseError, ReleaseStore, Version};
use ctxm_e2e::library_repo::LibraryRepo;
use ctxm_e2e::release_tags::{release, release_in_damaged_file, release_packed, ReleaseTag};
use ctxm_e2e::release_writing::{planned, refused_writing_nothing};
use ctxm_e2e::released_templates::{coding_released, commit_template};

fn version(text: &str) -> Version {
    Version::parse(text).expect("a version")
}

fn unusable(template: &str, reason: NameRefusal) -> ReleaseError {
    ReleaseError::UnusableName {
        template: template.to_string(),
        version: version("1.0"),
        reason: Box::new(reason),
    }
}

fn beside(template: &str, at: &str) -> NameRefusal {
    NameRefusal::BesideRelease {
        template: template.to_string(),
        version: version(at),
    }
}

// catches: a name git refuses as a tag written all the same, or refused as a failure to write
// the library instead of the named refusal, or after the commit was made.
#[test]
fn a_name_gits_rules_for_a_tag_refuse_is_the_named_refusal_and_writes_nothing() {
    for template in ["my notes", "drafts.lock/inner", "-coding", "a..b", "a~b"] {
        let library = LibraryRepo::init();
        commit_template(&library, template, "1.0");

        let refused = refused_writing_nothing(&library, &planned(&library, template, "1.0"));

        assert_eq!(refused, unusable(template, NameRefusal::ReferenceRules));
        assert!(refused.to_string().contains("git's rules"), "{refused}");
    }
}

// catches: a tag whose name git refuses, made by hand, listed as a release ctxm could never
// have made (main's ruling on 3C's r2 proposal).
#[test]
fn a_tag_named_as_git_refuses_is_no_release() {
    let library = LibraryRepo::init();
    let commit = commit_template(&library, "my notes", "1.0");
    release_packed(&library, &ReleaseTag::on(&commit, "my notes", "1.0"));

    let listed = library.open().list_releases("my notes").expect("listed");

    assert!(listed.is_empty(), "{listed:?}");
}

// catches: a version tagged since the plan, as a tag file, a line of `packed-refs` or a file git
// cannot read, replaced or moved by the release, or refused only after the commit was made.
#[test]
fn a_version_tagged_since_the_plan_in_any_form_is_already_released_and_never_moved() {
    let (library, _) = coding_released();
    let commit = commit_template(&library, "coding", "work after 2.0");
    commit_template(&library, "nix", "1.0");
    commit_template(&library, "team", "1.0");
    let plans = [
        planned(&library, "coding", "3.0"),
        planned(&library, "nix", "1.0"),
        planned(&library, "team", "1.0"),
    ];
    release(&library, &ReleaseTag::on(&commit, "coding", "3.0").at(500));
    release_packed(&library, &ReleaseTag::on(&commit, "nix", "1.0").at(500));
    release_in_damaged_file(&library, "team", "1.0");

    for plan in &plans {
        let refused = refused_writing_nothing(&library, plan);

        let expected = ReleaseError::AlreadyReleased {
            template: plan.template.to_string(),
            version: plan.version.clone(),
        };
        assert_eq!(refused, expected);
    }
}

// catches: a template named below a release (`team@2.0/more` beside `team@2.0`, kept as a file
// or packed) refused as a failure to write, or written beside it into `packed-refs`, where the
// pair hides one of them from git.
#[test]
fn a_template_named_below_a_release_is_refused_naming_that_release() {
    let tag_kinds: [fn(&LibraryRepo, &ReleaseTag); 2] = [release, release_packed];
    for tag_with in tag_kinds {
        let library = LibraryRepo::init();
        let commit = commit_template(&library, "team", "2.0");
        tag_with(&library, &ReleaseTag::on(&commit, "team", "2.0").at(100));
        commit_template(&library, "team@2.0/more", "1.0");

        let refused = refused_writing_nothing(&library, &planned(&library, "team@2.0/more", "1.0"));

        assert_eq!(refused, unusable("team@2.0/more", beside("team", "2.0")));
    }
}

// catches: a release whose tag would be the folder of another template's releases, kept as a
// file or packed, refused as a failure to write, or named without the release it sits beside.
#[test]
fn a_release_over_a_folder_of_releases_is_refused_naming_one_of_them() {
    let tag_kinds: [fn(&LibraryRepo, &ReleaseTag); 2] = [release, release_packed];
    for tag_with in tag_kinds {
        let library = LibraryRepo::init();
        commit_template(&library, "team", "2.0");
        let commit = commit_template(&library, "team@2.0/more", "1.0");
        tag_with(
            &library,
            &ReleaseTag::on(&commit, "team@2.0/more", "1.0").at(100),
        );
        let team = planned(&library, "team", "2.0");

        let refused = refused_writing_nothing(&library, &team);

        let expected = ReleaseError::UnusableName {
            template: "team".to_string(),
            version: version("2.0"),
            reason: Box::new(beside("team@2.0/more", "1.0")),
        };
        assert_eq!(refused, expected);
    }
}

// catches: a tag that is no release standing where the release's tag needs a folder (a tag
// `group` and the template `group/inner`), written over, refused after the commit was made, or
// refused without naming that tag.
#[test]
fn a_tag_that_is_no_release_in_the_way_is_refused_naming_that_tag() {
    let library = LibraryRepo::init();
    let commit = commit_template(&library, "group/inner", "1.0");
    let target = library
        .repository()
        .revparse_single(&commit)
        .expect("the commit");
    library
        .repository()
        .tag_lightweight("group", &target, false)
        .expect("a tag");

    let refused = refused_writing_nothing(&library, &planned(&library, "group/inner", "1.0"));

    let in_the_way = NameRefusal::BesideTag {
        tag: "group".to_string(),
    };
    assert_eq!(refused, unusable("group/inner", in_the_way));
    assert!(
        refused.to_string().contains("beside the tag `group`"),
        "{refused}"
    );
}
