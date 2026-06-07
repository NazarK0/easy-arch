use clap::Parser;

#[derive(Parser, Debug, Clone)]
#[command(name = "setup_arch")]
#[command(version = "0.1.0")]
#[command(about, long_about = None)]
pub struct Args {
    /// Path to JSON configuration file [Required]
    #[arg(short = 'c', long)]
    pub config_path: Option<String>,

    /// Boot mode (legacy BIOS or UEFI) [Optional]
    #[arg(short = 'b', long)]
    pub boot_mode: Option<String>,

    /// Root password (will be prompted if not provided) [Optional]
    #[arg(short = 'r', long)]
    pub root_password: Option<String>,

    /// User password (will be prompted if not provided) [Optional]
    #[arg(short = 'u', long)]
    pub user_password: Option<String>,

    /// Run in test mode (dry run, no actual commands executed) [Optional]
    #[arg(short, long)]
    pub test: bool,
}
