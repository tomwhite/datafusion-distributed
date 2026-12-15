use std::fmt::Write;
use std::path::Path;
use std::{env, fs};

/// Query directories, relative to the workspace root, embedded so a built
/// binary finds its queries wherever it runs.
const QUERY_DIRS: [&str; 3] = [
    "testdata/tpch/queries",
    "testdata/tpcds/queries",
    "testdata/clickbench/queries",
];

fn main() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../..");
    let mut out = String::from("pub(crate) static QUERIES: &[(&str, &[(&str, &str)])] = &[\n");
    for dir in QUERY_DIRS {
        let path = root.join(dir).canonicalize().expect("query directory");
        println!("cargo:rerun-if-changed={}", path.display());
        let mut files: Vec<_> = fs::read_dir(&path)
            .expect("readable query directory")
            .map(|entry| entry.expect("query directory entry").path())
            .filter(|file| file.extension().is_some_and(|ext| ext == "sql"))
            .collect();
        files.sort();
        writeln!(out, "    ({dir:?}, &[").unwrap();
        for file in files {
            let id = file
                .file_stem()
                .unwrap()
                .to_str()
                .expect("UTF-8 query name");
            writeln!(
                out,
                "        ({id:?}, include_str!({:?})),",
                file.display().to_string()
            )
            .unwrap();
        }
        writeln!(out, "    ]),").unwrap();
    }
    out.push_str("];\n");
    let generated = Path::new(&env::var("OUT_DIR").unwrap()).join("queries.rs");
    fs::write(generated, out).expect("writable OUT_DIR");
}
