use crossterm::{
    cursor,
    event::{self, Event, KeyCode, KeyEventKind},
    style::Stylize,
    terminal::{self, Clear, ClearType},
};

#[derive(clap::Subcommand)]
#[command(
    infer_subcommands = true,
    subcommand_help_heading = "Job1 Management Tools"
)]
pub enum Job1 {
    /// SG MAS monthly report
    Mas,
    /// SG SGX weekly report
    Sgx { name: String },
}

impl Job1 {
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

#[derive(clap::Subcommand)]
#[command(
    infer_subcommands = true,
    subcommand_help_heading = "Job Management Tools"
)]
pub enum Job {
    #[command()]
    Mas,
    Sgx {
        name: String,
    },
    Weekly,
    Adhoc,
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
            Self::Weekly | Self::Adhoc => {
                println!("weekly or adhoc");
                Ok(())
            }
        }
    }
}

impl std::str::FromStr for Job {
    type Err = String;
    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s {
            "Mas" => Ok(Self::Mas),
            "Sgx" => Ok(Self::Sgx {
                name: "risk dept".into(),
            }),
            "Weekly" => Ok(Self::Weekly),
            "Adhoc" => Ok(Self::Adhoc),
            _ => Err(String::from("unsupported command")),
        }
    }
}

fn render_choices<T: std::io::Write>(
    w: &mut T,
    choices: &[&str],
    selected: usize,
) -> std::io::Result<()> {
    for (i, c) in choices.iter().enumerate() {
        if i == selected {
            write!(w, "\r  {}", format!("> {c}").bold().cyan())?;
        } else {
            write!(w, "\r    {c}")?;
        }
        crossterm::execute!(w, Clear(ClearType::UntilNewLine))?;
        write!(w, "\r\n")?;
    }
    w.flush()?;
    Ok(())
}

pub fn ask_input() -> std::io::Result<&'static str> {
    let mut std_out = std::io::stdout();
    terminal::enable_raw_mode()?;
    crossterm::execute!(std_out, cursor::Hide)?;

    let choices = ["Mas", "Sgx", "Weekly", "Adhoc"];
    let mut selected = 0usize;

    loop {
        render_choices(&mut std_out, &choices, selected)?;
        crossterm::execute!(std_out, cursor::MoveUp(choices.len() as u16))?;
        if let Event::Key(x) = event::read()? {
            if x.kind != KeyEventKind::Press {
                continue;
            }
            match x.code {
                KeyCode::Up | KeyCode::Char('k') => {
                    selected = selected.saturating_sub(1);
                }
                KeyCode::Down | KeyCode::Char('j') if selected < choices.len() - 1 => {
                    selected += 1;
                }
                KeyCode::Enter => break,
                KeyCode::Esc => break,
                _ => {}
            }
        }
    }

    render_choices(&mut std_out, &choices, selected)?;
    crossterm::execute!(std_out, cursor::Show)?;
    terminal::disable_raw_mode()?;

    Ok(choices[selected])
}
