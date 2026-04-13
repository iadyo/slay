use clap::Parser;

#[derive(Parser, Debug)]
#[command(version, about)]
pub struct Args {
    #[arg(short, long)]
    pub port: u16,

    #[arg(short, long)]
    pub force: bool,
}
