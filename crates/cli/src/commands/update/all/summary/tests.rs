use super::*;

fn summary_of(endings: &[(&str, Ending)]) -> Summary {
    let mut summary = Summary::new("rust", false);
    for (path, ending) in endings {
        summary.add(path, *ending);
    }
    summary
}

#[test]
fn the_summary_lists_each_project_with_its_word() {
    let summary = summary_of(&[("/a", Ending::Updated), ("/b\t", Ending::NotDone)]);
    assert_eq!(
        summary.lines(),
        [
            "",
            "Summary of update --all rust:",
            "  updated      /a",
            "  not-done     /b\\t"
        ]
    );
}

#[test]
fn a_template_without_projects_says_so() {
    let lines = summary_of(&[]).lines();
    assert_eq!(
        lines,
        ["No project on this machine is registered for template rust: nothing to update."]
    );
}

#[test]
fn flagged_projects_do_not_change_the_exit_code() {
    let summary = summary_of(&[
        ("/a", Ending::Missing),
        ("/b", Ending::NotManaged),
        ("/c", Ending::Updated),
    ]);
    assert_eq!(summary.exit_status(), ExitStatus::Ok);
}

#[test]
fn a_failure_outranks_a_conflict_and_a_conflict_a_declined_project() {
    let failed = summary_of(&[("/a", Ending::Declined), ("/b", Ending::Failed)]);
    assert_eq!(failed.exit_status(), ExitStatus::Error);
    let conflicts = summary_of(&[("/a", Ending::Declined), ("/b", Ending::Conflicts)]);
    assert_eq!(conflicts.exit_status(), ExitStatus::Conflicts);
    let declined = summary_of(&[("/a", Ending::Declined), ("/b", Ending::Updated)]);
    assert_eq!(declined.exit_status(), ExitStatus::Aborted);
}

#[test]
fn conflicts_left_on_disk_stop_the_run_and_a_dry_run_never_does() {
    let written = Outcome {
        finish: Finish::Written,
        conflicts_left: true,
    };
    assert_eq!(Ending::after(written), Ending::Conflicts);
    assert!(Ending::after(written).stops());
    let reviewed = Outcome {
        finish: Finish::Reviewed,
        conflicts_left: true,
    };
    assert_eq!(Ending::after(reviewed), Ending::Reviewed);
}
