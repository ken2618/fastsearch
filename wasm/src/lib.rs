use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};
use wasm_bindgen::prelude::*;

#[wasm_bindgen(typescript_custom_section)]
const TYPES: &'static str = r#"
export type TypoTolerance = "off" | "standard";
export type OpenStatus = "ready" | "rebuild_needed";
export type ErrorCode = "invalid_config" | "invalid_document" | "not_available";
export interface Token { term: string; start: number; end: number; position: number }
export interface Field { name: string; weight: number }
export interface Config { fields: Field[]; typoTolerance?: TypoTolerance }
export interface Document { id: string; version: string; fields: Record<string, string> }
export type BatchOperation = { put: Document } | { delete: string };
export interface StoredBlob { name: string; bytes: Uint8Array }
export interface Commit { writes: StoredBlob[]; deletes: string[] }
export interface SearchOptions { limit?: number; offset?: number }
export interface Hit { id: string; score: number }
export interface SearchResults { hits: Hit[]; total: number }
export interface HighlightOptions { snippetLength?: number }
export interface TextRange { start: number; end: number }
export interface FieldHighlight { field: string; snippet: TextRange; matches: TextRange[] }
export interface DocumentVersion { id: string; version: string }
export interface FastSearchError extends Error { name: "FastSearchError"; code: ErrorCode; detail: string }
"#;

#[derive(Serialize)]
struct Token {
    term: String,
    start: u32,
    end: u32,
    position: u32,
}

#[derive(Deserialize)]
struct Field {
    name: String,
    weight: f64,
}

#[derive(Deserialize, Clone, Copy)]
#[serde(rename_all = "snake_case")]
enum TypoTolerance {
    Off,
    Standard,
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
struct Config {
    fields: Vec<Field>,
    #[serde(default)]
    typo_tolerance: Option<TypoTolerance>,
}

#[derive(Deserialize)]
struct Document {
    id: String,
    version: String,
    fields: BTreeMap<String, String>,
}

#[derive(Deserialize)]
#[serde(rename_all = "snake_case")]
enum BatchOperation {
    Put(Document),
    Delete(String),
}

#[derive(Serialize, Deserialize)]
struct StoredBlob {
    name: String,
    #[serde(with = "serde_bytes")]
    bytes: Vec<u8>,
}

#[derive(Serialize)]
struct Commit {
    writes: Vec<StoredBlob>,
    deletes: Vec<String>,
}

#[derive(Deserialize, Default)]
struct SearchOptions {
    #[serde(default)]
    limit: Option<u32>,
    #[serde(default)]
    offset: Option<u32>,
}

#[derive(Serialize)]
struct Hit {
    id: String,
    score: f64,
}

#[derive(Serialize)]
struct SearchResults {
    hits: Vec<Hit>,
    total: u32,
}

#[derive(Deserialize, Default)]
#[serde(rename_all = "camelCase")]
struct HighlightOptions {
    #[serde(default)]
    snippet_length: Option<u32>,
}

#[derive(Serialize)]
struct TextRange {
    start: u32,
    end: u32,
}

#[derive(Serialize)]
struct FieldHighlight {
    field: String,
    snippet: TextRange,
    matches: Vec<TextRange>,
}

#[derive(Serialize)]
struct DocumentVersion {
    id: String,
    version: String,
}

struct Utf16Offsets(Vec<u32>);

impl Utf16Offsets {
    fn new(text: &str) -> Self {
        let mut offsets = Vec::with_capacity(text.len() + 1);
        let mut offset = 0u32;
        offsets.push(0);
        for c in text.chars() {
            offset += c.len_utf16() as u32;
            offsets.push(offset);
        }
        Self(offsets)
    }

    fn at(&self, index: u32) -> u32 {
        self.0[index as usize]
    }

    fn range(&self, range: fastsearch::TextRange) -> TextRange {
        TextRange {
            start: self.at(range.start),
            end: self.at(range.end),
        }
    }
}

fn input<T: for<'de> Deserialize<'de>>(value: JsValue, what: &str) -> Result<T, JsValue> {
    serde_wasm_bindgen::from_value(value)
        .map_err(|error| JsValue::from(js_sys::TypeError::new(&format!("{what}: {error}"))))
}

fn optional<T: for<'de> Deserialize<'de> + Default>(
    value: Option<JsValue>,
    what: &str,
) -> Result<T, JsValue> {
    match value {
        Some(value) if !value.is_undefined() && !value.is_null() => input(value, what),
        _ => Ok(T::default()),
    }
}

fn output<T: Serialize>(value: &T) -> Result<JsValue, JsValue> {
    value
        .serialize(&serde_wasm_bindgen::Serializer::new().serialize_maps_as_objects(true))
        .map_err(|error| JsValue::from(js_sys::Error::new(&error.to_string())))
}

fn js_error(code: &str, detail: &str, message: &str) -> JsValue {
    let error = js_sys::Error::new(message);
    error.set_name("FastSearchError");
    let value = JsValue::from(error);
    let _ = js_sys::Reflect::set(&value, &"code".into(), &code.into());
    let _ = js_sys::Reflect::set(&value, &"detail".into(), &detail.into());
    value
}

fn fail(error: fastsearch::Error) -> JsValue {
    js_error(error.code(), error.detail(), &error.to_string())
}

fn core_document(document: Document) -> fastsearch::Document {
    document.fields.into_iter().fold(
        fastsearch::Document::new(document.id, document.version),
        |acc, (name, text)| acc.with_field(name, text),
    )
}

#[wasm_bindgen(unchecked_return_type = "Token[]")]
pub fn analyze(text: &str) -> Result<JsValue, JsValue> {
    let offsets = Utf16Offsets::new(text);
    let tokens: Vec<Token> = fastsearch::analyze(text)
        .into_iter()
        .map(|token| Token {
            start: offsets.at(token.start),
            end: offsets.at(token.end),
            term: token.term,
            position: token.position,
        })
        .collect();
    output(&tokens)
}

#[wasm_bindgen]
pub fn normalize(text: &str) -> String {
    fastsearch::normalize(text)
}

#[wasm_bindgen(js_name = interfaceVersion)]
pub fn interface_version() -> u32 {
    fastsearch::INTERFACE_VERSION
}

#[wasm_bindgen]
pub struct Engine {
    inner: fastsearch::Engine,
}

#[wasm_bindgen]
impl Engine {
    pub fn open(
        #[wasm_bindgen(unchecked_param_type = "Config")] config: JsValue,
        #[wasm_bindgen(unchecked_param_type = "StoredBlob[]")] stored: JsValue,
    ) -> Result<Engine, JsValue> {
        let config: Config = input(config, "config")?;
        let stored: Vec<StoredBlob> = input(stored, "stored")?;
        let fields = config
            .fields
            .into_iter()
            .map(|field| fastsearch::Field::new(field.name, field.weight))
            .collect();
        let typo_tolerance = match config.typo_tolerance {
            Some(TypoTolerance::Off) => fastsearch::TypoTolerance::Off,
            Some(TypoTolerance::Standard) | None => fastsearch::TypoTolerance::Standard,
        };
        let inner = fastsearch::Engine::open(
            fastsearch::Config::new(fields).with_typo_tolerance(typo_tolerance),
            stored
                .into_iter()
                .map(|blob| fastsearch::StoredBlob::new(blob.name, blob.bytes))
                .collect(),
        )
        .map_err(fail)?;
        Ok(Engine { inner })
    }

    #[wasm_bindgen(getter, unchecked_return_type = "OpenStatus")]
    pub fn status(&self) -> String {
        match self.inner.status() {
            fastsearch::OpenStatus::RebuildNeeded => "rebuild_needed",
            _ => "ready",
        }
        .to_owned()
    }

    pub fn put(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "Document")] document: JsValue,
    ) -> Result<(), JsValue> {
        let document: Document = input(document, "document")?;
        self.inner.put(core_document(document)).map_err(fail)
    }

    pub fn delete(&mut self, id: &str) -> Result<(), JsValue> {
        self.inner.delete(id).map_err(fail)
    }

    pub fn batch(
        &mut self,
        #[wasm_bindgen(unchecked_param_type = "BatchOperation[]")] operations: JsValue,
    ) -> Result<(), JsValue> {
        let operations: Vec<BatchOperation> = input(operations, "operations")?;
        self.inner
            .batch(
                operations
                    .into_iter()
                    .map(|operation| match operation {
                        BatchOperation::Put(document) => {
                            fastsearch::BatchOperation::Put(core_document(document))
                        }
                        BatchOperation::Delete(id) => fastsearch::BatchOperation::Delete(id),
                    })
                    .collect(),
            )
            .map_err(fail)
    }

    pub fn clear(&mut self) -> Result<(), JsValue> {
        self.inner.clear().map_err(fail)
    }

    #[wasm_bindgen(unchecked_return_type = "Commit")]
    pub fn commit(&mut self) -> Result<JsValue, JsValue> {
        let commit = self.inner.commit().map_err(fail)?;
        output(&Commit {
            writes: commit
                .writes
                .into_iter()
                .map(|blob| StoredBlob {
                    name: blob.name,
                    bytes: blob.bytes,
                })
                .collect(),
            deletes: commit.deletes,
        })
    }

    #[wasm_bindgen(unchecked_return_type = "SearchResults")]
    pub fn search(
        &self,
        query: &str,
        #[wasm_bindgen(unchecked_optional_param_type = "SearchOptions")] options: Option<JsValue>,
    ) -> Result<JsValue, JsValue> {
        let options: SearchOptions = optional(options, "options")?;
        let defaults = fastsearch::SearchOptions::default();
        let options = defaults
            .with_limit(options.limit.unwrap_or(defaults.limit))
            .with_offset(options.offset.unwrap_or(defaults.offset));
        let results = self.inner.search(query, &options).map_err(fail)?;
        output(&SearchResults {
            hits: results
                .hits
                .into_iter()
                .map(|hit| Hit {
                    id: hit.id,
                    score: hit.score,
                })
                .collect(),
            total: results.total,
        })
    }

    #[wasm_bindgen(unchecked_return_type = "FieldHighlight[]")]
    pub fn highlight(
        &self,
        query: &str,
        #[wasm_bindgen(unchecked_param_type = "Record<string, string>")] fields: JsValue,
        #[wasm_bindgen(unchecked_optional_param_type = "HighlightOptions")] options: Option<
            JsValue,
        >,
    ) -> Result<JsValue, JsValue> {
        let fields: BTreeMap<String, String> = input(fields, "fields")?;
        let options: HighlightOptions = optional(options, "options")?;
        let defaults = fastsearch::HighlightOptions::default();
        let options =
            defaults.with_snippet_length(options.snippet_length.unwrap_or(defaults.snippet_length));
        let highlights = self
            .inner
            .highlight(query, &fields, &options)
            .map_err(fail)?;
        let highlights: Vec<FieldHighlight> = highlights
            .into_iter()
            .map(|highlight| {
                let offsets = Utf16Offsets::new(
                    fields
                        .get(&highlight.field)
                        .map(String::as_str)
                        .unwrap_or(""),
                );
                FieldHighlight {
                    snippet: offsets.range(highlight.snippet),
                    matches: highlight
                        .matches
                        .into_iter()
                        .map(|range| offsets.range(range))
                        .collect(),
                    field: highlight.field,
                }
            })
            .collect();
        output(&highlights)
    }

    #[wasm_bindgen(unchecked_return_type = "DocumentVersion[]")]
    pub fn versions(&self) -> Result<JsValue, JsValue> {
        let versions: Vec<DocumentVersion> = self
            .inner
            .versions()
            .map_err(fail)?
            .into_iter()
            .map(|version| DocumentVersion {
                id: version.id,
                version: version.version,
            })
            .collect();
        output(&versions)
    }
}
