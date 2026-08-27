use clap::Parser;

fn main() {
    let cli = stcli::Cli::parse();
    println!("home: {}", cli.home);
    let _ = cli.run();
}
