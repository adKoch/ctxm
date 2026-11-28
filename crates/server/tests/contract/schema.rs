//! The part of JSON Schema the contract uses: `$ref`, `oneOf`, `const`, `enum`, `type`,
//! `pattern` (hex, and the version's), `minimum`, `maxLength`, `required`, `properties` and
//! `items`. A keyword or pattern it does not know fails the check, so a new one in the contract is
//! noticed here.

use ctxm_core::library::Version;
use serde_json::Value;

/// Keywords that describe and never constrain.
const NOTES: [&str; 4] = ["description", "summary", "discriminator", "examples"];

/// The `Version` schema's pattern, which stands for the core's grammar: a value is checked by
/// `Version::parse` itself, which also refuses what the pattern cannot say (a number too large, a
/// `.lock` ending).
const VERSION_PATTERN: &str =
    r"^(0|[1-9][0-9]*)\.(0|[1-9][0-9]*)(\.(0|[1-9][0-9]*))?(-[0-9A-Za-z-]+(\.[0-9A-Za-z-]+)*)?$";

pub struct Schemas<'a> {
    document: &'a Value,
}

impl<'a> Schemas<'a> {
    pub fn of(document: &'a Value) -> Self {
        Self { document }
    }

    /// `#/components/...` in the document.
    pub fn target(&self, reference: &str) -> &'a Value {
        let path = reference.strip_prefix("#/").expect("a local reference");
        let found = path.split('/').fold(self.document, |at, step| &at[step]);
        assert!(!found.is_null(), "{reference} is missing");
        found
    }

    pub fn validate(&self, schema: &Value, value: &Value, at: &str) -> Result<(), String> {
        let schema = schema.as_object().expect("a schema is an object");
        if let Some(reference) = schema.get("$ref").and_then(Value::as_str) {
            return self.validate(self.target(reference), value, at);
        }
        if let Some(choices) = schema.get("oneOf").and_then(Value::as_array) {
            return self.one_of(choices, value, at);
        }
        for (keyword, rule) in schema {
            self.keyword(keyword, rule, (value, at))?;
        }
        Ok(())
    }

    fn one_of(&self, choices: &[Value], value: &Value, at: &str) -> Result<(), String> {
        let matching = choices
            .iter()
            .filter(|choice| self.validate(choice, value, at).is_ok())
            .count();
        match matching {
            1 => Ok(()),
            count => Err(format!("{at}: {count} of the oneOf choices match {value}")),
        }
    }

    // One match over the keywords reads better than splitting it (clean-code, Exceptions).
    fn keyword(
        &self,
        keyword: &str,
        rule: &Value,
        (value, at): (&Value, &str),
    ) -> Result<(), String> {
        let holds = match keyword {
            "const" => value == rule,
            "enum" => rule.as_array().expect("a list").contains(value),
            "type" => is_type(rule, value),
            "pattern" => value
                .as_str()
                .is_none_or(|text| matches_pattern(rule, text)),
            "maxLength" => value
                .as_str()
                .is_none_or(|text| text.chars().count() as u64 <= rule.as_u64().unwrap()),
            "minimum" => value
                .as_f64()
                .is_none_or(|number| number >= rule.as_f64().unwrap()),
            "required" => is_complete(rule, value),
            "properties" => return self.properties(rule, value, at),
            "items" => return self.items(rule, value, at),
            "additionalProperties" => true,
            known if NOTES.contains(&known) => true,
            unknown => panic!("the schema check does not know `{unknown}`"),
        };
        match holds {
            true => Ok(()),
            false => Err(format!("{at}: {value} breaks `{keyword}: {rule}`")),
        }
    }

    /// Every field the object has must be a property the schema names.
    fn properties(&self, rule: &Value, value: &Value, at: &str) -> Result<(), String> {
        let Some(object) = value.as_object() else {
            return Ok(());
        };
        let properties = rule.as_object().expect("properties are an object");
        for (name, field) in object {
            let schema = properties
                .get(name)
                .ok_or_else(|| format!("{at}: `{name}` is not in the contract"))?;
            self.validate(schema, field, &format!("{at}.{name}"))?;
        }
        Ok(())
    }

    fn items(&self, rule: &Value, value: &Value, at: &str) -> Result<(), String> {
        let Some(items) = value.as_array() else {
            return Ok(());
        };
        let mut each = items.iter().enumerate();
        each.try_for_each(|(index, item)| self.validate(rule, item, &format!("{at}[{index}]")))
    }
}

fn is_type(rule: &Value, value: &Value) -> bool {
    let names: Vec<&str> = match rule {
        Value::String(name) => vec![name.as_str()],
        Value::Array(names) => names.iter().filter_map(Value::as_str).collect(),
        _ => panic!("a type is a name or a list"),
    };
    names.iter().any(|name| match *name {
        "object" => value.is_object(),
        "array" => value.is_array(),
        "string" => value.is_string(),
        "integer" => value.is_i64() || value.is_u64(),
        "boolean" => value.is_boolean(),
        "null" => value.is_null(),
        other => panic!("unknown type {other}"),
    })
}

fn is_complete(rule: &Value, value: &Value) -> bool {
    let Some(object) = value.as_object() else {
        return true;
    };
    let required = rule.as_array().expect("a list").iter();
    required
        .filter_map(Value::as_str)
        .all(|name| object.contains_key(name))
}

fn matches_pattern(rule: &Value, text: &str) -> bool {
    match rule.as_str() {
        Some(VERSION_PATTERN) => Version::parse(text).is_ok(),
        _ => is_hex_pattern(rule, text),
    }
}

/// `^[0-9a-f]{n}$` or `^[0-9a-f]{m,n}$`, the contract's other patterns.
fn is_hex_pattern(rule: &Value, text: &str) -> bool {
    let pattern = rule.as_str().expect("a pattern is text");
    let counts = pattern
        .strip_prefix("^[0-9a-f]{")
        .and_then(|rest| rest.strip_suffix("}$"))
        .unwrap_or_else(|| panic!("the schema check does not know the pattern {pattern}"));
    let (low, high) = counts.split_once(',').unwrap_or((counts, counts));
    let length = low.parse().unwrap()..=high.parse().unwrap();
    let hex = |byte: u8| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte);
    length.contains(&text.len()) && text.bytes().all(hex)
}
