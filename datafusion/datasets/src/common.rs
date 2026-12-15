use datafusion::common::{DataFusionError, internal_err};
use datafusion::prelude::{ParquetReadOptions, SessionContext};
use std::fs;
use std::path::Path;

/// Returns the workspace root directory (two levels above this crate).
pub(crate) fn workspace_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(2)
        .expect("datasets crate should be at datafusion/datasets in the workspace")
}

include!(concat!(env!("OUT_DIR"), "/queries.rs"));

fn queries(path: &str) -> &'static [(&'static str, &'static str)] {
    QUERIES
        .iter()
        .find(|(dir, _)| *dir == path)
        .map(|(_, queries)| *queries)
        .unwrap_or_else(|| panic!("{path} isn't one of build.rs's query directories"))
}

pub fn get_queries(path: &str) -> Vec<String> {
    let mut result: Vec<String> = queries(path).iter().map(|(id, _)| id.to_string()).collect();

    // Each element might be something like q12 or custom2.
    // This orders the string list by the parsed integer number inside an arbitrary string.
    result.sort_by(|a, b| {
        // Extract numbers from both strings
        let extract_number = |s: &str| -> Option<u32> {
            s.chars()
                .filter(|c| c.is_ascii_digit())
                .collect::<String>()
                .parse::<u32>()
                .ok()
        };

        match (extract_number(a), extract_number(b)) {
            (Some(num_a), Some(num_b)) => num_a.cmp(&num_b),
            (Some(_), None) => std::cmp::Ordering::Less,
            (None, Some(_)) => std::cmp::Ordering::Greater,
            (None, None) => a.cmp(b), // Fall back to lexicographic ordering
        }
    });
    result
}

pub fn get_query(path: &str, id: &str) -> Result<String, DataFusionError> {
    match queries(path).iter().find(|(query, _)| *query == id) {
        Some((_, sql)) => Ok(sql.trim().to_string()),
        None => internal_err!("Query not found: {path}/{id}.sql"),
    }
}

pub async fn register_tables(
    ctx: &SessionContext,
    data_path: &Path,
) -> Result<(), DataFusionError> {
    for entry in fs::read_dir(data_path)? {
        let path = entry?.path();
        if path.is_dir() {
            let table_name = path.file_name().unwrap().to_str().unwrap();
            let _ = ctx
                .register_parquet(
                    table_name,
                    path.to_str().unwrap(),
                    ParquetReadOptions::default(),
                )
                .await;
        }
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_dataset_has_its_queries_embedded() {
        assert_eq!(crate::tpch::get_queries().len(), 22);
        assert_eq!(crate::tpcds::get_queries().len(), 99);
        assert_eq!(crate::clickbench::get_queries().len(), 43);
        assert!(crate::tpch::get_query("q1").unwrap().starts_with("select"));
        assert!(get_query("testdata/tpch/queries", "q0").is_err());
    }
}
