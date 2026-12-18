use std::collections::{BTreeMap, HashSet};

use crate::error::{Error, Result};
use crate::model::{
    BatchOperation, Commit, Config, Document, DocumentVersion, FieldHighlight, HighlightOptions,
    OpenStatus, SearchOptions, SearchResults, StoredBlob,
};

#[derive(Debug)]
pub struct Engine {
    config: Config,
    status: OpenStatus,
}

impl Engine {
    pub fn open(config: Config, stored: Vec<StoredBlob>) -> Result<Self> {
        validate_config(&config)?;
        if !stored.is_empty() {
            return Err(Error::not_available("load"));
        }
        Ok(Self {
            config,
            status: OpenStatus::Ready,
        })
    }

    pub fn status(&self) -> OpenStatus {
        self.status
    }

    pub fn config(&self) -> &Config {
        &self.config
    }

    pub fn put(&mut self, document: Document) -> Result<()> {
        self.validate_document(&document)?;
        Err(Error::not_available("put"))
    }

    pub fn delete(&mut self, id: &str) -> Result<()> {
        validate_id(id)?;
        Err(Error::not_available("delete"))
    }

    pub fn batch(&mut self, operations: Vec<BatchOperation>) -> Result<()> {
        for operation in &operations {
            match operation {
                BatchOperation::Put(document) => self.validate_document(document)?,
                BatchOperation::Delete(id) => validate_id(id)?,
            }
        }
        Err(Error::not_available("batch"))
    }

    pub fn clear(&mut self) -> Result<()> {
        Err(Error::not_available("clear"))
    }

    pub fn commit(&mut self) -> Result<Commit> {
        Err(Error::not_available("commit"))
    }

    pub fn search(&self, query: &str, options: &SearchOptions) -> Result<SearchResults> {
        let _ = (query, options);
        Err(Error::not_available("search"))
    }

    pub fn highlight(
        &self,
        query: &str,
        fields: &BTreeMap<String, String>,
        options: &HighlightOptions,
    ) -> Result<Vec<FieldHighlight>> {
        self.validate_fields(fields)?;
        let _ = (query, options);
        Err(Error::not_available("highlight"))
    }

    pub fn versions(&self) -> Result<Vec<DocumentVersion>> {
        Err(Error::not_available("versions"))
    }

    fn validate_document(&self, document: &Document) -> Result<()> {
        validate_id(&document.id)?;
        self.validate_fields(&document.fields)
    }

    fn validate_fields(&self, fields: &BTreeMap<String, String>) -> Result<()> {
        match fields
            .keys()
            .find(|name| !self.config.fields.iter().any(|field| &field.name == *name))
        {
            Some(name) => Err(Error::invalid_document(format!("unknown field \"{name}\""))),
            None => Ok(()),
        }
    }
}

fn validate_config(config: &Config) -> Result<()> {
    if config.fields.is_empty() {
        return Err(Error::invalid_config("at least one field is required"));
    }
    let mut names = HashSet::with_capacity(config.fields.len());
    for field in &config.fields {
        if field.name.is_empty() {
            return Err(Error::invalid_config("a field name is empty"));
        }
        if !names.insert(field.name.as_str()) {
            return Err(Error::invalid_config(format!(
                "field \"{}\" appears more than once",
                field.name
            )));
        }
        if !field.weight.is_finite() || field.weight <= 0.0 {
            return Err(Error::invalid_config(format!(
                "field \"{}\" needs a weight above zero",
                field.name
            )));
        }
    }
    Ok(())
}

fn validate_id(id: &str) -> Result<()> {
    if id.is_empty() {
        return Err(Error::invalid_document("the id is empty"));
    }
    Ok(())
}
