use clap::{
    Parser, Subcommand,
    builder::{
        Styles,
        styling::{AnsiColor, Effects},
    },
};

mod job;
mod watch;

static HELP_TEMPLATE: &str = "\
{before-help}{name} {version}
{author}
{about}

{usage-heading}
  {usage}

{all-args}{after-help}";

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .placeholder(AnsiColor::Green.on_default());

#[derive(Parser)]
#[command(
    name = "stcli",
    about = "Job runner tool",
    author = "Stewart Li <stewartlisg@gmail.com>",
    version = env!("CARGO_PKG_VERSION"),
    long_version = concat!(env!("CARGO_PKG_VERSION"), " (", env!("HOME"), ")"),
    help_template(HELP_TEMPLATE),
    styles = STYLES,
    infer_subcommands = true,
)]
pub struct Cli {
    #[arg(env = "HOME", hide = true)]
    pub home: String,
    #[command(subcommand)]
    cmd: Cmd,
}

impl Cli {
    pub fn run(self) -> std::io::Result<()> {
        self.cmd.run()
    }
}

#[derive(Subcommand)]
#[command(infer_subcommands = true)]
enum Cmd {
    /// FA3 init setuup
    Setup,
    /// Routine job runner
    #[command(flatten)]
    Job(job::Job),
    /// Watch a file or dir
    #[command(alias = "hex")]
    Watch(watch::Watcher),
    /// Run external bash command
    #[command(external_subcommand)]
    External(Vec<String>),
}

impl Cmd {
    fn run(&self) -> std::io::Result<()> {
        match self {
            Self::Setup => {
                println!("audit job setup");
                Ok(())
            }
            Self::Job(x) => x.run(),
            Self::Watch(x) => {
                println!("{:?}", x);
                Ok(())
            }
            Self::External(x) => {
                println!("external cmd run: {:?}", x);
                Ok(())
            }
        }
    }
}
