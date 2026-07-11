use clap::{ArgAction, Parser};

#[derive(Parser)]
#[command(version, about, long_about = None)]
pub struct Cli {
    #[arg(long, action = ArgAction::SetTrue, help = "enable stdio mode")]
    pub stdio: bool,

    #[arg(long, value_name = "LSP_PORT", default_value = "9090")]
    pub port: Option<String>,

    #[arg(long, value_name = "LSP_HOST", default_value = "127.0.0.1")]
    pub host: Option<String>,
}
