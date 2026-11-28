use super::*;

/// Each risk's place in `ALL`. The `match` names every variant, so a new one stops the build until
/// it has a place; a place past the end of `ALL` is a constant index out of bounds, which stops
/// the build too, until `ALL` holds it.
fn listed(risk: CodeRisk) -> CodeRisk {
    match risk {
        CodeRisk::Executable => CodeRisk::ALL[0],
        CodeRisk::Envrc => CodeRisk::ALL[1],
        CodeRisk::McpServers => CodeRisk::ALL[2],
        CodeRisk::ClaudeSettings => CodeRisk::ALL[3],
        CodeRisk::Script => CodeRisk::ALL[4],
        CodeRisk::GitFolder => CodeRisk::ALL[5],
    }
}

/// The first place in `ALL` holding `risk`.
fn first_place(risk: CodeRisk) -> Option<usize> {
    CodeRisk::ALL.iter().position(|listed| *listed == risk)
}

/// catches: a `CodeRisk` left out of `ALL` (the build stops), an entry of `ALL` repeated so a
/// variant is missing (`[…, Script, Script]` with `GitFolder` gone), or an entry out of the
/// place `listed` gives it, so a mark word is missing from the list the contract and the web
/// types are compared with.
#[test]
fn every_code_risk_is_listed_once_in_its_place() {
    for (place, risk) in CodeRisk::ALL.into_iter().enumerate() {
        assert_eq!(
            listed(risk),
            risk,
            "`ALL` holds {} in its place",
            risk.name()
        );
        assert_eq!(
            first_place(risk),
            Some(place),
            "`ALL` lists {} twice",
            risk.name()
        );
    }
}
