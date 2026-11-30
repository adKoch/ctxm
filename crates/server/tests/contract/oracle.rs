//! The API contract as a test oracle: a reply must have a status the operation lists in
//! `docs/api/openapi.yaml` and a JSON body that matches that response's schema. Objects are
//! closed: a field the schema does not name is a mismatch, so the server cannot drift from the
//! contract unseen.

use std::collections::BTreeSet;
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
        enum_words(&self.document["components"]["schemas"][schema], schema)
    }

    /// The words of an `enum` written in place on `property` of the object schema `schema`
    /// (`ReviewedFile.change`), which has no schema of its own to name.
    pub fn property_words(&self, schema: &str, property: &str) -> Vec<String> {
        let held = &self.document["components"]["schemas"][schema]["properties"][property];
        enum_words(held, &format!("{schema}.{property}"))
    }

    /// The words a `oneOf` schema is told apart by: the keys of its discriminator's mapping.
    pub fn discriminated_words(&self, schema: &str) -> Vec<String> {
        let mapping = &self.document["components"]["schemas"][schema]["discriminator"]["mapping"];
        let mapping = mapping.as_object();
        let mapping = mapping.unwrap_or_else(|| panic!("no discriminator mapping on {schema}"));
        mapping.keys().cloned().collect()
    }

    /// The `operationId` of every operation of the contract, in the document's order.
    pub fn operation_ids(&self) -> Vec<String> {
        let ids = self
            .operations()
            .filter_map(|method| method["operationId"].as_str());
        ids.map(str::to_string).collect()
    }

    /// The whole body of the `BadRequest` example `name` (`undeclaredParameter`): its word, its
    /// message and its `cli`, as every operation that lists `400` answers it.
    pub fn bad_request_example(&self, name: &str) -> Value {
        let example = &self.document["components"]["responses"]["BadRequest"]["content"]
            ["application/json"]["examples"][name]["value"];
        assert!(!example.is_null(), "no BadRequest example {name}");
        example.clone()
    }

    /// The names of the query parameters `operation` declares as required.
    pub fn required_query_parameters(&self, operation: &str) -> BTreeSet<String> {
        let query = self.query_parameters(operation).into_iter();
        let required = query.filter(|parameter| is_required(parameter));
        required.map(parameter_name).collect()
    }

    /// The names of the query parameters `operation` declares but does not require.
    pub fn optional_query_parameters(&self, operation: &str) -> BTreeSet<String> {
        let query = self.query_parameters(operation).into_iter();
        let optional = query.filter(|parameter| !is_required(parameter));
        optional.map(parameter_name).collect()
    }

    fn query_parameters(&self, operation: &str) -> Vec<&Value> {
        let parameters = self.operation(operation)["parameters"].as_array();
        let parameters = parameters.into_iter().flatten().map(|it| self.resolved(it));
        let query = parameters.filter(|parameter| parameter["in"] == "query");
        query.collect()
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

/// The words of `schema`'s `enum`; `named` says which schema lacks one.
fn enum_words(schema: &Value, named: &str) -> Vec<String> {
    let words = schema["enum"].as_array();
    let words = words.unwrap_or_else(|| panic!("no enum schema {named}"));
    words
        .iter()
        .map(|word| word.as_str().unwrap().to_string())
        .collect()
}

fn is_required(parameter: &Value) -> bool {
    parameter["required"].as_bool() == Some(true)
}

fn parameter_name(parameter: &Value) -> String {
    parameter["name"].as_str().expect("a name").to_string()
}
