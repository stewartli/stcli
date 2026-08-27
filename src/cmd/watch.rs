use std::path::PathBuf;

#[derive(Debug, clap::Args)]
pub struct Watcher {
    #[arg(long)]
    debug: bool,
    #[arg(long, value_name = "PATH")]
    target: Option<PathBuf>,
}
