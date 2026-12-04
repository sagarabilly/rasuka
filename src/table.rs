use std::path::Path;

use anyhow::{bail, Context, Result};
use csv::{ReaderBuilder, StringRecord};

pub struct Table {
    pub headers: StringRecord,
    pub rows: Vec<StringRecord>,
}

impl Table {
    pub fn load(path: &Path) -> Result<Self> {
        let mut reader = ReaderBuilder::new()
            .has_headers(true)
            .trim(csv::Trim::All)
            .from_path(path)
            .with_context(|| format!("could not open {}", path.display()))?;

        let headers = reader.headers()?.clone();
        let rows = reader
            .records()
            .collect::<Result<Vec<_>, _>>()
            .with_context(|| format!("failed to parse {}", path.display()))?;

        Ok(Table { headers, rows })
    }

    pub fn column(&self, name: &str) -> Result<usize> {
        match self.headers.iter().position(|h| h == name) {
            Some(i) => Ok(i),
            None => {
                let available: Vec<_> = self.headers.iter().map(|h| format!("'{h}'")).collect();
                bail!(
                    "no column named '{name}' (available: {})",
                    available.join(", ")
                )
            }
        }
    }

    pub fn name(&self, idx: usize) -> &str {
        &self.headers[idx]
    }

    /// Values in column `idx` that parse as numbers. Empty cells and text are skipped.
    pub fn numbers(&self, idx: usize) -> Vec<f64> {
        self.rows
            .iter()
            .filter_map(|r| number(r.get(idx)?))
            .collect()
    }

    /// Columns where every filled-in cell is a number (missing markers like NA are fine).
    pub fn numeric_columns(&self) -> Vec<usize> {
        (0..self.headers.len())
            .filter(|&i| {
                let mut seen = false;
                for cell in self.rows.iter().filter_map(|r| r.get(i)) {
                    if is_missing(cell) {
                        continue;
                    }
                    if number(cell).is_none() {
                        return false;
                    }
                    seen = true;
                }
                seen
            })
            .collect()
    }
}

pub fn number(cell: &str) -> Option<f64> {
    cell.parse::<f64>().ok().filter(|v| v.is_finite())
}

fn is_missing(cell: &str) -> bool {
    matches!(
        cell.to_ascii_lowercase().as_str(),
        "" | "na" | "n/a" | "nan" | "null" | "none" | "-"
    )
}
