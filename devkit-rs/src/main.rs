use clap::Parser;
use devkit_core::Cli;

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
        devkit_core::Commands::Plugin(args) => {
            let mut manager = devkit_plugin::PluginManager::new();
            unsafe {
                manager.load_all("./plugins")?;
                manager.load_all("~/.devkit/plugins")?;
            }

            if let Some(plugin) = manager.plugins.get(&args.name) {
                plugin.execute(args.args)?;
            } else {
                anyhow::bail!(
                    "Plugin '{}' not found. Available plugins: {:?}",
                    args.name,
                    manager.plugins.keys().collect::<Vec<_>>()
                );
            }
        }
    }

    Ok(())
}
