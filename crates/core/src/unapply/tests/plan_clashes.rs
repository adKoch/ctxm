//! Taking one template out of several carries the clash warning of the templates left
//! (REQ-010 d).

use crate::library::tests::plan_clash_support::{
    at_commit, builtins, library, opened, project_of, released,
};
use crate::unapply::{plan_unapplying, TakeOut, Unapplying};

// catches: taking a template out leaves the warning off for two versions the templates left
// still read.
#[test]
fn the_templates_left_warn_of_their_clash() {
    let library = library();
    let project = project_of(vec![
        released(&library, "python", "1.0"),
        at_commit("extra", &opened(&library)),
        released(&library, "godot", "1.0"),
    ]);
    let project_builtins = builtins();
    let request = TakeOut {
        template: "extra",
        project: &project_builtins,
    };

    let Unapplying::Others(plan) = plan_unapplying(library.library(), &project, &request).unwrap()
    else {
        panic!("two templates are left");
    };

    let [group] = plan.clashes().groups() else {
        panic!("one pair of pins: {:?}", plan.clashes())
    };
    assert_eq!(group.replaced, library.pin("coding", "2.0"));
    assert_eq!(group.used, library.pin("coding", "3.0"));
}
