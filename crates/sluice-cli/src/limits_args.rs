use clap::Args;

use crate::Size;

#[derive(Debug, Clone, Default, Args)]
pub struct LimitsArgs {
    #[arg(long, help = "Largest file, such as 5GB, or none")]
    pub file_size: Option<Size>,
    #[arg(
        long,
        help = "Space for everyone or for the app, such as 100GB, or none"
    )]
    pub space: Option<Size>,
}
