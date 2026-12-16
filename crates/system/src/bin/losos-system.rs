//! The client: `losos-system start|stop|restart|reload UNIT` and
//! `losos-system update [--reboot]`.

use std::process::ExitCode;

use losos_system::{Client, Failure, Verb};

/// What the command line asks for.
enum Order {
    Manage(Verb, String),
    Update { reboot: bool },
}

impl Order {
    fn parse(args: &[String]) -> Result<Self, Failure> {
        let words: Vec<&str> = args.iter().map(String::as_str).collect();
        match words.as_slice() {
            ["update"] => Ok(Self::Update { reboot: false }),
            ["update", "--reboot"] => Ok(Self::Update { reboot: true }),
            [verb, unit] => Verb::from_name(verb)
                .map(|verb| Self::Manage(verb, (*unit).to_owned()))
                .ok_or_else(|| Failure::new(format!("{verb:?} is not a command"))),
            _ => Err(Failure::new(
                "usage: losos-system start|stop|restart|reload UNIT | update [--reboot]",
            )),
        }
    }

    fn run(&self) -> Result<(), Failure> {
        let client = Client::connect()?;
        match self {
            Self::Manage(verb, unit) => client.manage(*verb, unit),
            Self::Update { reboot } => client.update(*reboot),
        }
    }
}

fn main() -> ExitCode {
    let args: Vec<String> = std::env::args().skip(1).collect();
    match Order::parse(&args).and_then(|order| order.run()) {
        Ok(()) => ExitCode::SUCCESS,
        Err(failure) => {
            eprintln!("{failure}");
            if let Some(help) = failure.help() {
                eprintln!("help: {help}");
            }
            ExitCode::FAILURE
        }
    }
}
