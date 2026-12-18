use std::collections::BTreeMap;
use std::path::PathBuf;

use fastsearch::{
    BatchOperation, Config, Document, Engine, Field, HighlightOptions, OpenStatus, SearchOptions,
    StoredBlob, TypoTolerance, analyze,
};
use serde_json::Value;

fn load(name: &str) -> Value {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../tests/cases")
        .join(name);
    let text = std::fs::read_to_string(&path).unwrap();
    let value: Value = serde_json::from_str(&text).unwrap();
    assert_eq!(value["format"], 1, "{name}: unknown format");
    value
}

fn string(value: &Value) -> String {
    value.as_str().unwrap().to_owned()
}

fn number(value: &Value) -> u32 {
    value.as_u64().unwrap() as u32
}

fn fields(value: &Value) -> BTreeMap<String, String> {
    value
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, text)| (name.clone(), string(text)))
        .collect()
}

fn config(value: &Value) -> Config {
    let fields = value["fields"]
        .as_array()
        .unwrap()
        .iter()
        .map(|field| Field::new(string(&field["name"]), field["weight"].as_f64().unwrap()))
        .collect();
    let typo_tolerance = match value.get("typo_tolerance").and_then(Value::as_str) {
        Some("off") => TypoTolerance::Off,
        _ => TypoTolerance::Standard,
    };
    Config::new(fields).with_typo_tolerance(typo_tolerance)
}

fn document(value: &Value) -> Document {
    fields(&value["fields"]).into_iter().fold(
        Document::new(string(&value["id"]), string(&value["version"])),
        |acc, (name, text)| acc.with_field(name, text),
    )
}

fn stored(value: &Value) -> Vec<StoredBlob> {
    value
        .as_array()
        .unwrap()
        .iter()
        .map(|blob| {
            let bytes = blob["bytes"]
                .as_array()
                .unwrap()
                .iter()
                .map(|byte| byte.as_u64().unwrap() as u8)
                .collect();
            StoredBlob::new(string(&blob["name"]), bytes)
        })
        .collect()
}

fn outcome<T>(result: fastsearch::Result<T>) -> Value {
    match result {
        Ok(_) => serde_json::json!({ "ok": true }),
        Err(error) => serde_json::json!({ "error": error.code() }),
    }
}

fn call(engine: &mut Engine, step: &Value) -> Value {
    let options = step.get("options").cloned().unwrap_or(Value::Null);
    match step["method"].as_str().unwrap() {
        "put" => outcome(engine.put(document(&step["document"]))),
        "delete" => outcome(engine.delete(step["id"].as_str().unwrap())),
        "batch" => {
            let operations = step["operations"]
                .as_array()
                .unwrap()
                .iter()
                .map(|operation| match operation.get("put") {
                    Some(put) => BatchOperation::Put(document(put)),
                    None => BatchOperation::Delete(string(&operation["delete"])),
                })
                .collect();
            outcome(engine.batch(operations))
        }
        "clear" => outcome(engine.clear()),
        "commit" => outcome(engine.commit()),
        "search" => {
            let defaults = SearchOptions::default();
            let options = defaults
                .with_limit(options.get("limit").map(number).unwrap_or(defaults.limit))
                .with_offset(options.get("offset").map(number).unwrap_or(defaults.offset));
            outcome(engine.search(step["query"].as_str().unwrap(), &options))
        }
        "highlight" => {
            let defaults = HighlightOptions::default();
            let options = defaults.with_snippet_length(
                options
                    .get("snippet_length")
                    .map(number)
                    .unwrap_or(defaults.snippet_length),
            );
            outcome(engine.highlight(
                step["query"].as_str().unwrap(),
                &fields(&step["fields"]),
                &options,
            ))
        }
        "versions" => outcome(engine.versions()),
        method => panic!("unknown method {method}"),
    }
}

#[test]
fn analyze_cases() {
    let cases = load("analyze.json");
    let mut failures = Vec::new();
    for case in cases["analyze"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        let actual: Vec<Value> = analyze(case["text"].as_str().unwrap())
            .into_iter()
            .map(|token| {
                serde_json::json!({
                    "term": token.term,
                    "start": token.start,
                    "end": token.end,
                    "position": token.position,
                })
            })
            .collect();
        let actual = Value::Array(actual);
        if actual != case["tokens"] {
            failures.push(format!(
                "{name}\n  expected {}\n  actual   {actual}",
                case["tokens"]
            ));
        }
    }
    assert!(failures.is_empty(), "\n{}", failures.join("\n"));
}

#[test]
fn engine_cases() {
    let cases = load("engine.json");
    for case in cases["engine"].as_array().unwrap() {
        let name = case["name"].as_str().unwrap();
        match Engine::open(config(&case["config"]), stored(&case["stored"])) {
            Ok(mut engine) => {
                let status = match engine.status() {
                    OpenStatus::RebuildNeeded => "rebuild_needed",
                    _ => "ready",
                };
                assert_eq!(
                    case["open"],
                    serde_json::json!({ "status": status }),
                    "{name}"
                );
                for (index, step) in case["calls"].as_array().unwrap().iter().enumerate() {
                    assert_eq!(
                        call(&mut engine, step),
                        step["expect"],
                        "{name} call {index}"
                    );
                }
            }
            Err(error) => {
                assert_eq!(
                    case["open"],
                    serde_json::json!({ "error": error.code() }),
                    "{name}"
                );
            }
        }
    }
}
