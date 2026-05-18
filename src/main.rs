use std::env;
use std::process::ExitCode;

include!(concat!(env!("OUT_DIR"), "/lookups.rs"));

fn main() -> ExitCode {
    let args: Vec<String> = env::args().collect();

    if args.len() > 1 && args[1] == "--complete" {
        for (name, _) in LOOKUPS {
            println!("{name}");
        }
        return ExitCode::SUCCESS;
    }

    match args.len() {
        1 => {
            println!("Available lookups:\n");
            for (name, _) in LOOKUPS {
                println!("  {name}");
            }
            ExitCode::SUCCESS
        }
        2 => {
            let name = &args[1];
            match LOOKUPS.iter().find(|(n, _)| n == name) {
                Some((_, content)) => {
                    print_content(content);
                    ExitCode::SUCCESS
                }
                None => {
                    eprintln!("unknown lookup: {name}");
                    eprintln!(
                        "available: {}",
                        LOOKUPS
                            .iter()
                            .map(|(n, _)| *n)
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
