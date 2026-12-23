//! Prints the full update for a project as JSON:
//! `cargo run -p velix-compiler --example dump -- examples/hello src/main.tsx`

use velix_compiler::Compiler;
use velix_protocol::ServerMessage;

fn main() {
    let mut args = std::env::args().skip(1);
    let root = args.next().expect("usage: dump <project root> [entry]");
    let entry = args.next().unwrap_or_else(|| "src/main.tsx".to_string());
    match Compiler::new(root, &entry).build_all() {
        Ok(update) => println!("{}", ServerMessage::Update(update.into_update(1)).to_json()),
        Err(errors) => {
            eprintln!("{errors}");
            std::process::exit(1);
        }
    }
}
