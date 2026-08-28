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

static AFTER_HELP: &str = "\
Getting started

  stcli init     # Create worktree and branch
  stcli new      # Switch to worktree";

const STYLES: Styles = Styles::styled()
    .header(AnsiColor::Yellow.on_default().effects(Effects::BOLD))
    .usage(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .literal(AnsiColor::Green.on_default().effects(Effects::BOLD))
    .placeholder(AnsiColor::Green.on_default())
    .error(AnsiColor::Red.on_default());

#[derive(Parser)]
#[command(
    name = "stcli",
    bin_name = "mytool",
    about = "Job runner tool",
    long_about = None,
    author = "Jack Ma <ma@gmail.com>",
    version = env!("CARGO_PKG_VERSION"),
    long_version = concat!(env!("CARGO_PKG_VERSION"), " (", env!("HOME"), ")"),
    propagate_version = true,
    help_template(HELP_TEMPLATE),
    styles = STYLES,
    infer_subcommands = true,
    arg_required_else_help = true,
    before_help = "©CA Analytics 2024",
    after_help = "©CA Analytics 2026",
    after_long_help = AFTER_HELP,
)]
pub struct Cli {
    #[arg(short = 'm', long, env = "HOME", hide = true)]
    pub home: String,
    #[arg(long, value_name = "PAIR", default_value = "hello=again")]
    key: Option<MyKey>,
    #[arg(long, action = clap::ArgAction::SetFalse, default_value_t = true, help_heading = "Database Options")]
    server: bool,
    #[command(subcommand)]
    cmd: Cmd,
}

impl Cli {
    pub fn run(self) -> std::io::Result<()> {
        let key = self.key.unwrap();
        println!("key = {}, val = {}", key.k, key.v);
        println!("server start: {}", self.server);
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
    Job1(job::Job1),
    /// Routine job runner via user input
    #[command(name = "do")]
    Job,
    /// Watch a file or dir
    #[command(alias = "hex", next_help_heading = "Core Actions")]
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
            Self::Job1(x) => x.run(),
            Self::Job => {
                let res: job::Job = job::ask_input().unwrap().parse().unwrap();
                res.run()
            }
            Self::Watch(x) => {
                println!("{:?}", x);
                Ok(())
            }
            Self::External(x) => {
                exec(x);
                Ok(())
            }
        }
    }
}

fn exec(x: &[String]) {
    let res = std::process::Command::new(&x[0])
        .args(&x[1..])
        .output()
        .unwrap();
    let mut std_out = String::from_utf8_lossy(&res.stdout).into_owned();
    let std_err = String::from_utf8_lossy(&res.stderr);
    if !std_err.is_empty() {
        std_out.push_str("\nerror:\n");
        std_out.push_str(&std_err);
    }
    if !res.status.success() {
        std_out.push_str(&format!("\nexit status: {}", res.status));
    }
}

#[derive(Clone)]
struct MyKey {
    k: String,
    v: String,
}

impl std::str::FromStr for MyKey {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        if let Some((k, v)) = s.split_once('=') {
            Ok(Self {
                k: k.into(),
                v: v.into(),
            })
        } else {
            Err("require k=v".to_string())
        }
    }
}
