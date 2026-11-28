//! The API contract as a test oracle: a reply must have a status the operation lists in
//! `docs/api/openapi.yaml` and a JSON body that matches that response's schema. Objects are
//! closed: a field the schema does not name is a mismatch, so the server cannot drift from the
//! contract unseen.

use std::path::PathBuf;
use std::sync::OnceLock;

use ctxm_e2e::server_sandbox::Reply;
use serde_json::Value;

use super::schema::Schemas;

pub struct Contract {
    document: Value,
}

/// Read once per test binary.
pub fn contract() -> &'static Contract {
    static CONTRACT: OnceLock<Contract> = OnceLock::new();
    CONTRACT.get_or_init(Contract::load)
}

impl Contract {
    fn load() -> Self {
        let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../docs/api/openapi.yaml");
        let text = std::fs::read_to_string(path).expect("the contract is readable");
        let document = serde_norway::from_str(&text).expect("the contract is YAML");
        Self { document }
    }

    /// The reply's body, once its status and body match what `operation` promises.
    pub fn check(&self, operation: &str, reply: &Reply) -> Value {
        let body: Value = serde_json::from_slice(&reply.body)
            .unwrap_or_else(|_| panic!("{operation}: a JSON body, got {}", reply.text()));
        let schema = self.response_schema(operation, reply.status);
        let schemas = Schemas::of(&self.document);
        if let Err(problem) = schemas.validate(&schema, &body, "$") {
            panic!("{operation} {}: {problem}\n{body:#}", reply.status);
        }
        body
    }

    fn response_schema(&self, operation: &str, status: u16) -> Value {
        let found = self.operation(operation);
        let response = &found["responses"][status.to_string()];
        assert!(
            !response.is_null(),
            "{operation} does not list status {status}"
        );
        let response = self.resolved(response);
        response["content"]["application/json"]["schema"].clone()
    }

    /// The words of a string schema's `enum` (the fixed words that cross the boundary).
    pub fn words(&self, schema: &str) -> Vec<String> {
        let words = self.document["components"]["schemas"][schema]["enum"].as_array();
        let words = words.unwrap_or_else(|| panic!("no enum schema {schema}"));
        words
            .iter()
            .map(|word| word.as_str().unwrap().to_string())
            .collect()
    }

    /// The `operationId` of every operation tagged `tag`, in the document's order.
    pub fn operations_tagged(&self, tag: &str) -> Vec<String> {
        let tagged = |method: &&Value| {
            method["tags"]
                .as_array()
                .is_some_and(|tags| tags.contains(&tag.into()))
        };
        let ids = self
            .operations()
            .filter(tagged)
            .filter_map(|method| method["operationId"].as_str());
        ids.map(str::to_string).collect()
    }

    fn operation(&self, id: &str) -> &Value {
        let mut found = self
            .operations()
            .filter(|method| method["operationId"] == id);
        found.next().unwrap_or_else(|| panic!("no operation {id}"))
    }

    fn operations(&self) -> impl Iterator<Item = &Value> {
        let paths = self.document["paths"].as_object().expect("paths");
        paths
            .values()
            .filter_map(Value::as_object)
            .flat_map(|m| m.values())
    }

    fn resolved<'a>(&'a self, value: &'a Value) -> &'a Value {
        match value["$ref"].as_str() {
            Some(reference) => Schemas::of(&self.document).target(reference),
            None => value,
        }
    }
}
