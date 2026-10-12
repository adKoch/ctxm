use super::*;

fn ended(finish: Finish, conflicts_left: bool) -> ExitStatus {
    Outcome {
        finish,
        conflicts_left,
    }
    .exit_status()
}

#[test]
fn conflicts_left_on_disk_give_exit_code_2() {
    assert_eq!(ended(Finish::Written, true), ExitStatus::Conflicts);
    assert_eq!(ended(Finish::UpToDate, true), ExitStatus::Conflicts);
    assert_eq!(ended(Finish::Written, false), ExitStatus::Ok);
}

#[test]
fn a_dry_run_succeeds_and_a_declined_update_is_aborted_whatever_it_planned() {
    assert_eq!(ended(Finish::Reviewed, true), ExitStatus::Ok);
    assert_eq!(ended(Finish::Declined, true), ExitStatus::Aborted);
}
