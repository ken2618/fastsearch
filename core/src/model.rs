use std::collections::BTreeMap;

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Field {
    pub name: String,
    pub weight: f64,
}

impl Field {
    pub fn new(name: impl Into<String>, weight: f64) -> Self {
        Self {
            name: name.into(),
            weight,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
pub enum TypoTolerance {
    Off,
    #[default]
    Standard,
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Config {
    pub fields: Vec<Field>,
    pub typo_tolerance: TypoTolerance,
}

impl Config {
    pub fn new(fields: Vec<Field>) -> Self {
        Self {
            fields,
            typo_tolerance: TypoTolerance::default(),
        }
    }

    pub fn with_typo_tolerance(mut self, typo_tolerance: TypoTolerance) -> Self {
        self.typo_tolerance = typo_tolerance;
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Document {
    pub id: String,
    pub version: String,
    pub fields: BTreeMap<String, String>,
}

impl Document {
    pub fn new(id: impl Into<String>, version: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            version: version.into(),
            fields: BTreeMap::new(),
        }
    }

    pub fn with_field(mut self, name: impl Into<String>, text: impl Into<String>) -> Self {
        self.fields.insert(name.into(), text.into());
        self
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BatchOperation {
    Put(Document),
    Delete(String),
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct StoredBlob {
    pub name: String,
    pub bytes: Vec<u8>,
}

impl StoredBlob {
    pub fn new(name: impl Into<String>, bytes: Vec<u8>) -> Self {
        Self {
            name: name.into(),
            bytes,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Commit {
    pub writes: Vec<StoredBlob>,
    pub deletes: Vec<String>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum OpenStatus {
    Ready,
    RebuildNeeded,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct SearchOptions {
    pub limit: u32,
    pub offset: u32,
}

impl SearchOptions {
    pub const DEFAULT_LIMIT: u32 = 20;

    pub fn with_limit(mut self, limit: u32) -> Self {
        self.limit = limit;
        self
    }

    pub fn with_offset(mut self, offset: u32) -> Self {
        self.offset = offset;
        self
    }
}

impl Default for SearchOptions {
    fn default() -> Self {
        Self {
            limit: Self::DEFAULT_LIMIT,
            offset: 0,
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
#[non_exhaustive]
pub struct Hit {
    pub id: String,
    pub score: f64,
}

#[derive(Debug, Clone, PartialEq, Default)]
#[non_exhaustive]
pub struct SearchResults {
    pub hits: Vec<Hit>,
    pub total: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct HighlightOptions {
    pub snippet_length: u32,
}

impl HighlightOptions {
    pub const DEFAULT_SNIPPET_LENGTH: u32 = 160;

    pub fn with_snippet_length(mut self, snippet_length: u32) -> Self {
        self.snippet_length = snippet_length;
        self
    }
}

impl Default for HighlightOptions {
    fn default() -> Self {
        Self {
            snippet_length: Self::DEFAULT_SNIPPET_LENGTH,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub struct TextRange {
    pub start: u32,
    pub end: u32,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct FieldHighlight {
    pub field: String,
    pub snippet: TextRange,
    pub matches: Vec<TextRange>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct DocumentVersion {
    pub id: String,
    pub version: String,
}
