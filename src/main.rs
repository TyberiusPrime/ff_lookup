use std::env;
use std::fs;
use std::path::Path;
use std::process::ExitCode;

fn load_lookups(dir: &Path) -> Vec<(String, String)> {
    let mut entries: Vec<(String, String)> = Vec::new();
    for entry in fs::read_dir(dir).expect("failed to read lookup directory") {
        let entry = entry.expect("failed to read directory entry");
        let path = entry.path();
        if path.extension().is_some_and(|e| e == "md") {
            let stem = path.file_stem().unwrap().to_str().unwrap().to_string();
            let content = fs::read_to_string(&path).expect("failed to read lookup file");
            entries.push((stem, content));
        }
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    entries
}

fn main() -> ExitCode {
    let dir = match env::var("FF_LOOKUP_DIR") {
        Ok(d) => d,
        Err(_) => {
            eprintln!("FF_LOOKUP_DIR environment variable must be set");
            return ExitCode::FAILURE;
        }
    };

    let lookups = load_lookups(Path::new(&dir));
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 && args[1] == "--complete" {
        for (name, _) in &lookups {
            println!("{name}");
        }
        return ExitCode::SUCCESS;
    }

    match args.len() {
        1 => {
            println!("Available lookups:\n");
            for (name, _) in &lookups {
                println!("  {name}");
            }
            ExitCode::SUCCESS
        }
        2 => {
            let name = &args[1];
            match lookups.iter().find(|(n, _)| n == name) {
                Some((_, content)) => {
                    print_content(content);
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("unknown lookup: {name}");
                    eprintln!(
                        "available: {}",
                        lookups
                            .iter()
                            .map(|(n, _)| n.as_str())
                            .collect::<Vec<_>>()
                            .join(", ")
                    );
                    ExitCode::FAILURE
                }
            }
        }
        _ => {
            eprintln!("usage: ff-lookup [--complete] [name]");
            ExitCode::FAILURE
        }
    }
}

fn print_content(content: &str) {
    let mut skin = termimad::MadSkin::default();
    skin.headers[0].align = termimad::Alignment::Left;
    skin.print_text(content);
}
