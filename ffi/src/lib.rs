use std::collections::HashMap;
use std::fmt;
use std::sync::{Arc, Mutex, MutexGuard};

uniffi::setup_scaffolding!();

#[derive(Debug, Clone, uniffi::Record)]
pub struct Token {
    pub term: String,
    pub start: u32,
    pub end: u32,
    pub position: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Field {
    pub name: String,
    pub weight: f64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum TypoTolerance {
    Off,
    Standard,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Config {
    pub fields: Vec<Field>,
    #[uniffi(default = None)]
    pub typo_tolerance: Option<TypoTolerance>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Document {
    pub id: String,
    pub version: String,
    pub fields: HashMap<String, String>,
}

#[derive(Debug, Clone, uniffi::Enum)]
pub enum BatchOperation {
    Put { document: Document },
    Delete { id: String },
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct StoredBlob {
    pub name: String,
    pub bytes: Vec<u8>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Commit {
    pub writes: Vec<StoredBlob>,
    pub deletes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, uniffi::Enum)]
pub enum OpenStatus {
    Ready,
    RebuildNeeded,
}

#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct SearchOptions {
    #[uniffi(default = None)]
    pub limit: Option<u32>,
    #[uniffi(default = None)]
    pub offset: Option<u32>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct Hit {
    pub id: String,
    pub score: f64,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct SearchResults {
    pub hits: Vec<Hit>,
    pub total: u32,
}

#[derive(Debug, Clone, Default, uniffi::Record)]
pub struct HighlightOptions {
    #[uniffi(default = None)]
    pub snippet_length: Option<u32>,
}

#[derive(Debug, Clone, Copy, uniffi::Record)]
pub struct TextRange {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct FieldHighlight {
    pub field: String,
    pub snippet: TextRange,
    pub matches: Vec<TextRange>,
}

#[derive(Debug, Clone, uniffi::Record)]
pub struct DocumentVersion {
    pub id: String,
    pub version: String,
}

#[derive(Debug, Clone, PartialEq, Eq, uniffi::Error)]
pub enum FastSearchError {
    InvalidConfig { reason: String },
    InvalidDocument { reason: String },
    NotAvailable { feature: String },
}

impl FastSearchError {
    pub fn code(&self) -> &'static str {
        match self {
            FastSearchError::InvalidConfig { .. } => "invalid_config",
            FastSearchError::InvalidDocument { .. } => "invalid_document",
            FastSearchError::NotAvailable { .. } => "not_available",
        }
    }
}

impl fmt::Display for FastSearchError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            FastSearchError::InvalidConfig { reason } => write!(f, "invalid config: {reason}"),
            FastSearchError::InvalidDocument { reason } => write!(f, "invalid document: {reason}"),
            FastSearchError::NotAvailable { feature } => {
                write!(f, "{feature} is not available yet")
            }
        }
    }
}

impl std::error::Error for FastSearchError {}

impl From<fastsearch::Error> for FastSearchError {
    fn from(error: fastsearch::Error) -> Self {
        let detail = error.detail().to_owned();
        match error.code() {
            "invalid_config" => FastSearchError::InvalidConfig { reason: detail },
            "invalid_document" => FastSearchError::InvalidDocument { reason: detail },
            _ => FastSearchError::NotAvailable { feature: detail },
        }
    }
}

impl From<fastsearch::Token> for Token {
    fn from(token: fastsearch::Token) -> Self {
        Self {
            term: token.term,
            start: token.start,
            end: token.end,
            position: token.position,
        }
    }
}

impl From<Config> for fastsearch::Config {
    fn from(config: Config) -> Self {
        let fields = config
            .fields
            .into_iter()
            .map(|field| fastsearch::Field::new(field.name, field.weight))
            .collect();
        let typo_tolerance = match config.typo_tolerance {
            Some(TypoTolerance::Off) => fastsearch::TypoTolerance::Off,
            Some(TypoTolerance::Standard) | None => fastsearch::TypoTolerance::Standard,
        };
        fastsearch::Config::new(fields).with_typo_tolerance(typo_tolerance)
    }
}

impl From<Document> for fastsearch::Document {
    fn from(document: Document) -> Self {
        document.fields.into_iter().fold(
            fastsearch::Document::new(document.id, document.version),
            |acc, (name, text)| acc.with_field(name, text),
        )
    }
}

impl From<BatchOperation> for fastsearch::BatchOperation {
    fn from(operation: BatchOperation) -> Self {
        match operation {
            BatchOperation::Put { document } => fastsearch::BatchOperation::Put(document.into()),
            BatchOperation::Delete { id } => fastsearch::BatchOperation::Delete(id),
        }
    }
}

impl From<StoredBlob> for fastsearch::StoredBlob {
    fn from(blob: StoredBlob) -> Self {
        fastsearch::StoredBlob::new(blob.name, blob.bytes)
    }
}

impl From<fastsearch::StoredBlob> for StoredBlob {
    fn from(blob: fastsearch::StoredBlob) -> Self {
        Self {
            name: blob.name,
            bytes: blob.bytes,
        }
    }
}

impl From<fastsearch::OpenStatus> for OpenStatus {
    fn from(status: fastsearch::OpenStatus) -> Self {
        match status {
            fastsearch::OpenStatus::RebuildNeeded => OpenStatus::RebuildNeeded,
            _ => OpenStatus::Ready,
        }
    }
}

impl From<fastsearch::TextRange> for TextRange {
    fn from(range: fastsearch::TextRange) -> Self {
        Self {
            start: range.start,
            end: range.end,
        }
    }
}

#[uniffi::export]
pub fn analyze(text: String) -> Vec<Token> {
    fastsearch::analyze(&text)
        .into_iter()
        .map(Token::from)
        .collect()
}

#[uniffi::export]
pub fn normalize(text: String) -> String {
    fastsearch::normalize(&text)
}

#[uniffi::export]
pub fn interface_version() -> u32 {
    fastsearch::INTERFACE_VERSION
}

#[derive(uniffi::Object)]
pub struct Engine {
    inner: Mutex<fastsearch::Engine>,
}

impl Engine {
    fn engine(&self) -> MutexGuard<'_, fastsearch::Engine> {
        self.inner
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner())
    }
}

#[uniffi::export]
impl Engine {
    #[uniffi::constructor]
    pub fn open(config: Config, stored: Vec<StoredBlob>) -> Result<Arc<Self>, FastSearchError> {
        let engine =
            fastsearch::Engine::open(config.into(), stored.into_iter().map(Into::into).collect())?;
        Ok(Arc::new(Self {
            inner: Mutex::new(engine),
        }))
    }

    pub fn status(&self) -> OpenStatus {
        self.engine().status().into()
    }

    pub fn put(&self, document: Document) -> Result<(), FastSearchError> {
        Ok(self.engine().put(document.into())?)
    }

    pub fn delete(&self, id: String) -> Result<(), FastSearchError> {
        Ok(self.engine().delete(&id)?)
    }

    pub fn batch(&self, operations: Vec<BatchOperation>) -> Result<(), FastSearchError> {
        Ok(self
            .engine()
            .batch(operations.into_iter().map(Into::into).collect())?)
    }

    pub fn clear(&self) -> Result<(), FastSearchError> {
        Ok(self.engine().clear()?)
    }

    pub fn commit(&self) -> Result<Commit, FastSearchError> {
        let commit = self.engine().commit()?;
        Ok(Commit {
            writes: commit.writes.into_iter().map(Into::into).collect(),
            deletes: commit.deletes,
        })
    }

    #[uniffi::method(default(options = None))]
    pub fn search(
        &self,
        query: String,
        options: Option<SearchOptions>,
    ) -> Result<SearchResults, FastSearchError> {
        let options = options.unwrap_or_default();
        let defaults = fastsearch::SearchOptions::default();
        let options = defaults
            .with_limit(options.limit.unwrap_or(defaults.limit))
            .with_offset(options.offset.unwrap_or(defaults.offset));
        let results = self.engine().search(&query, &options)?;
        Ok(SearchResults {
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

    #[uniffi::method(default(options = None))]
    pub fn highlight(
        &self,
        query: String,
        fields: HashMap<String, String>,
        options: Option<HighlightOptions>,
    ) -> Result<Vec<FieldHighlight>, FastSearchError> {
        let options = options.unwrap_or_default();
        let defaults = fastsearch::HighlightOptions::default();
        let options =
            defaults.with_snippet_length(options.snippet_length.unwrap_or(defaults.snippet_length));
        let fields = fields.into_iter().collect();
        let highlights = self.engine().highlight(&query, &fields, &options)?;
        Ok(highlights
            .into_iter()
            .map(|highlight| FieldHighlight {
                field: highlight.field,
                snippet: highlight.snippet.into(),
                matches: highlight.matches.into_iter().map(Into::into).collect(),
            })
            .collect())
    }

    pub fn versions(&self) -> Result<Vec<DocumentVersion>, FastSearchError> {
        Ok(self
            .engine()
            .versions()?
            .into_iter()
            .map(|version| DocumentVersion {
                id: version.id,
                version: version.version,
            })
            .collect())
    }
}
