//! Structured `(template, presets)` identity, shorthand parsing, and bare-name resolution
//! (REQ-014 §10, §13; behaviour `apply-multiple-instances`).

use crate::history::{
    resolve_instance_index, AmbiguousInstance, InstanceParseError, InstanceReference,
    TemplateInstance,
};
use crate::library::PresetError;

fn inst(template: &str, presets: &[&str]) -> TemplateInstance {
    TemplateInstance::new(template, presets.iter().map(|s| s.to_string()).collect())
}

// catches: canonical labels dropping presets or treating preset order as insignificant.
#[test]
fn instance_labels_format_plain_and_order_significant_presets() {
    let plain = TemplateInstance::plain("agent");
    let first = inst("agent", &["claude", "strict"]);
    let reversed = inst("agent", &["strict", "claude"]);

    assert_eq!(plain.label(), "agent");
    assert_eq!(first.label(), "agent(claude,strict)");
    assert_eq!(reversed.label(), "agent(strict,claude)");
    assert_ne!(first, reversed);
}

// catches: shorthand parser mishandling `template(p1,p2)` or `template(p1,p2)@version`.
#[test]
fn shorthand_parses_plain_preset_and_versioned_references() {
    let plain = InstanceReference::parse("agent").unwrap();
    assert_eq!(plain.instance, TemplateInstance::plain("agent"));
    assert_eq!(plain.version, None);

    let with_presets = InstanceReference::parse("agent(claude,strict)").unwrap();
    assert_eq!(with_presets.instance, inst("agent", &["claude", "strict"]));
    assert_eq!(with_presets.version, None);

    let versioned = InstanceReference::parse("agent(claude,strict)@1.2").unwrap();
    assert_eq!(versioned.instance, inst("agent", &["claude", "strict"]));
    assert_eq!(versioned.version.as_ref().unwrap().to_string(), "1.2");
    assert_eq!(versioned.to_string(), "agent(claude,strict)@1.2");
}

// catches: malformed shorthand, empty/duplicate presets, or hostile characters accepted or printed raw.
#[test]
fn shorthand_refuses_malformed_or_hostile_preset_lists_and_escapes_errors() {
    assert!(matches!(
        InstanceReference::parse("agent(claude"),
        Err(InstanceParseError::MalformedShorthand(_))
    ));
    assert!(matches!(
        InstanceReference::parse("agent()"),
        Err(InstanceParseError::Preset(PresetError::EmptyList))
    ));
    assert!(matches!(
        InstanceReference::parse("agent(a,a)"),
        Err(InstanceParseError::Preset(PresetError::Duplicate { .. }))
    ));

    let hostile = "agent(bad\u{202e}\x1b[31m)";
    let message = InstanceReference::parse(hostile).unwrap_err().to_string();
    assert!(!message.contains('\x1b'), "raw ESC: {message:?}");
    assert!(!message.contains('\u{202e}'), "raw bidi: {message:?}");
}

// catches: bare-name resolution picking a preset instance silently instead of preferring plain
// or returning a structured ambiguity error listing applied preset instances.
#[test]
fn bare_name_resolution_prefers_plain_and_refuses_ambiguous_preset_instances() {
    let both = [inst("agent", &["claude"]), inst("agent", &["antigravity"])];
    let error = resolve_instance_index(&both, &TemplateInstance::plain("agent")).unwrap_err();
    assert_eq!(
        error,
        AmbiguousInstance {
            template: "agent".to_string(),
            applied: both.to_vec(),
        }
    );
    let message = error.to_string();
    assert!(message.contains("agent(claude)") && message.contains("agent(antigravity)"));
    assert!(message.contains("-p") && message.contains("--preset"));

    let with_plain = [inst("agent", &["claude"]), TemplateInstance::plain("agent")];
    assert_eq!(
        resolve_instance_index(&with_plain, &TemplateInstance::plain("agent")),
        Ok(Some(1))
    );
    assert_eq!(
        resolve_instance_index(&both, &inst("agent", &["codex"])),
        Ok(None)
    );
}
