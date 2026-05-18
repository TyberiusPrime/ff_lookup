use std::env;
use std::fs;
use std::path::Path;

fn main() {
    let lookup_dir = Path::new("lookup");
    println!("cargo:rerun-if-changed=lookup");

    let mut entries: Vec<(String, String)> = Vec::new();

    if let Ok(dir) = fs::read_dir(lookup_dir) {
        for entry in dir.flatten() {
            let path = entry.path();
            if path.extension().is_some_and(|e| e == "md") {
                println!("cargo:rerun-if-changed={}", path.display());
                let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
                let content = fs::read_to_string(&path).unwrap();
                entries.push((stem, content));
            }
        }
    }

    entries.sort_by(|a, b| a.0.cmp(&b.0));

    let out_dir = env::var("OUT_DIR").unwrap();
    let dest_path = Path::new(&out_dir).join("lookups.rs");

    let mut code = String::from("static LOOKUPS: &[(&str, &str)] = &[\n");

    for (name, content) in &entries {
        let n = needed_hashes(content);
        let hashes = "#".repeat(n + 1);
        code.push_str(&format!(
            "    (\"{name}\", r{hashes}\"{content}\"{hashes}),\n"
        ));
    }

    code.push_str("];\n");

    fs::write(&dest_path, code).unwrap();
}

fn needed_hashes(s: &str) -> usize {
    let mut max = 0;
    let mut count = 0;
    let mut after_quote = false;
    for c in s.chars() {
        match c {
            '"' => {
                after_quote = true;
                count = 0;
            }
            '#' if after_quote => {
                count += 1;
                max = max.max(count);
            }
            _ => {
                after_quote = false;
                count = 0;
            }
        }
    }
    max
}
