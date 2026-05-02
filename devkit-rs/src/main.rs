use devkit_core::Cli;
use clap::Parser;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    env_logger::init();
    let cli = Cli::parse();
    let format = cli.get_format();

    match cli.command {
        devkit_core::Commands::Sys(args) => {
            devkit_sys::handle_sys_command(args.command, format).await?;
        }
        devkit_core::Commands::Media(args) => {
            devkit_media::handle_media_command(args.command).await?;
        }
        devkit_core::Commands::Convert(args) => {
            devkit_convert::handle_convert_command(args.command).await?;
        }
        devkit_core::Commands::Dashboard => {
            devkit_tui::run_dashboard().await?;
        }
    }

    Ok(())
}
