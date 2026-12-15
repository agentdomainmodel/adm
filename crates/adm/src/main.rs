use clap::Parser;

#[derive(Parser)]
#[command(name = "adm", version = adm_core::VERSION, about = "Agent domain model engine")]
struct Cli {}

fn main() {
    let _ = Cli::parse();
}
