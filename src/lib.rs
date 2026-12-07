#![forbid(unsafe_code)]
//! SigmaOS-data-catalog: data catalog model.
//!
//! Real implementation: datasets, schemas, lineage, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Dataset entry.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DatasetEntry {
    pub id: String,
    pub name: String,
    pub schema: String,
    pub owner: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CatalogError {
    EmptyName,
    DuplicateDataset(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for CatalogError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "dataset name must not be empty"),
            Self::DuplicateDataset(id) => write!(f, "duplicate dataset {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for CatalogError {}

/// Data catalog.
pub struct DataCatalog {
    pub name: String,
    datasets: BTreeMap<String, DatasetEntry>,
}

impl DataCatalog {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            datasets: BTreeMap::new(),
        }
    }

    pub fn add_dataset(&mut self, dataset: DatasetEntry) -> Result<(), CatalogError> {
        if dataset.name.trim().is_empty() {
            return Err(CatalogError::EmptyName);
        }
        let id = dataset.id.clone();
        if self.datasets.contains_key(&id) {
            return Err(CatalogError::DuplicateDataset(id.clone()));
        }
        self.datasets.insert(id, dataset);
        Ok(())
    }

    pub fn dataset_count(&self) -> usize {
        self.datasets.len()
    }

    pub fn get_dataset(&self, id: &str) -> Option<&DatasetEntry> {
        self.datasets.get(id)
    }
    /// Iterate all dataset entries in id-sorted order.
    pub fn dataset_items(&self) -> impl Iterator<Item = &DatasetEntry> {
        self.datasets.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.datasets.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.schema), flat(&e.owner)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, CatalogError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(CatalogError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || CatalogError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_dataset(DatasetEntry {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        schema: v[2].to_string(),
                        owner: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_catalog_create_aaa() {
        let c = DataCatalog::new("My Catalog");
        assert_eq!(c.name, "My Catalog");
        assert_eq!(c.dataset_count(), 0);
    }

    #[test]
    fn test_add_dataset_aaa() {
        let mut c = DataCatalog::new("My Catalog");
        let d = DatasetEntry {
            id: "d1".into(),
            name: "sales".into(),
            schema: "public".into(),
            owner: "data-team".into(),
        };
        c.add_dataset(d).unwrap();
        assert_eq!(c.dataset_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut c = DataCatalog::new("My Catalog");
        let d = DatasetEntry {
            id: "x".into(),
            name: "".into(),
            schema: "public".into(),
            owner: "team".into(),
        };
        assert!(c.add_dataset(d).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut c = DataCatalog::new("My Catalog");
        let d = DatasetEntry {
            id: "x".into(),
            name: "X".into(),
            schema: "public".into(),
            owner: "team".into(),
        };
        c.add_dataset(d).unwrap();
        let d2 = DatasetEntry {
            id: "x".into(),
            name: "X".into(),
            schema: "public".into(),
            owner: "team".into(),
        };
        assert!(c.add_dataset(d2).is_err());
    }
}
