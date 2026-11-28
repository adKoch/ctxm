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

/// catches: a new `CodeRisk` left out of `ALL`, so its mark word is missing from the list the
/// contract and the web types are compared with; the `match` in `listed` stops building until the
/// variant has a place, and this test fails until that place in `ALL` holds it.
#[test]
fn every_code_risk_is_listed() {
    for risk in CodeRisk::ALL {
        assert_eq!(
            listed(risk),
            risk,
            "`ALL` holds {} in its place",
            risk.name()
        );
    }
}
