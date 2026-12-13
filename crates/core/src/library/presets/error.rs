//! Why a preset or preset list was refused. Every untrusted name is printed escaped so it cannot
//! forge lines in a message (ADR-008).

use std::fmt;

use super::name::PresetNameProblem;
use crate::library::names::Names;
use crate::library::store::StoreError;
use crate::library::variables::VariableProblem;

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PresetError {
    Store(StoreError),
    EmptyList,
    InvalidName {
        name: String,
        problem: PresetNameProblem,
    },
    Duplicate {
        name: String,
    },
    Unknown {
        name: String,
    },
    Unreadable {
        name: String,
        message: String,
    },
    InvalidVariable {
        preset: String,
        name: String,
        problem: VariableProblem,
    },
}

impl PresetError {
    /// The message with untrusted names shown in `names`' form (`Names::Escaped` for Display,
    /// `Names::Raw` for an adapter that escapes the whole field once).
    pub(crate) fn message(&self, names: Names) -> String {
        match self {
            Self::Store(error) => error.to_string(),
            Self::EmptyList => "preset list must not be empty".to_string(),
            Self::InvalidName { name, problem } => {
                format!("preset name {} is refused: {problem}", names.quoted(name))
            }
            Self::Duplicate { name } => {
                format!("preset {} is listed more than once", names.quoted(name))
            }
            Self::Unknown { name } => format!("preset {} does not exist", names.quoted(name)),
            Self::Unreadable { name, message } => format!(
                "preset {} is invalid: {}",
                names.quoted(name),
                names.with_lines(message)
            ),
            Self::InvalidVariable {
                preset,
                name,
                problem,
            } => format!(
                "preset {}: variable {} is refused: {problem}",
                names.quoted(preset),
                names.quoted(name)
            ),
        }
    }
}

impl From<StoreError> for PresetError {
    fn from(error: StoreError) -> Self {
        Self::Store(error)
    }
}

impl fmt::Display for PresetError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.message(Names::Escaped))
    }
}

impl std::error::Error for PresetError {}
