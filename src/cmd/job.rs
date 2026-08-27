#[derive(clap::Subcommand)]
#[command(infer_subcommands = true)]
pub enum Job {
    /// SG MAS monthly report
    #[command()]
    Mas,
    /// SG SGX weekly report
    Sgx { name: String },
}

impl Job {
    pub fn run(&self) -> std::io::Result<()> {
        match self {
            Self::Mas => {
                println!("client cmd setup");
                Ok(())
            }
            Self::Sgx { name } => {
                println!("hook {name}");
                Ok(())
            }
        }
    }
}
