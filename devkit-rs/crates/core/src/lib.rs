use clap::{Parser, Subcommand};
use serde::{Deserialize, Serialize};

#[derive(Parser, Debug)]
#[command(name = "devkit")]
#[command(version, about = "High-performance, extensible Rust CLI toolkit", long_about = None)]
pub struct Cli {
    /// Global output format
    #[arg(short, long, value_enum, default_value = "pretty", global = true)]
    pub format: OutputFormat,

    /// Output as JSON (shortcut for --format json)
    #[arg(long, global = true)]
    pub json: bool,

    /// Output as CSV (shortcut for --format csv)
    #[arg(long, global = true)]
    pub csv: bool,

    #[command(subcommand)]
    pub command: Commands,
}

impl Cli {
    pub fn get_format(&self) -> OutputFormat {
        if self.json {
            OutputFormat::Json
        } else if self.csv {
            OutputFormat::Csv
        } else {
            self.format
        }
    }
}

#[derive(Subcommand, Debug)]
pub enum Commands {
    /// System inspection and monitoring
    Sys(SysArgs),
    /// File and Media Processing
    Media(MediaArgs),
    /// Document and Archive Conversion
    Convert(ConvertArgs),
    /// Interactive TUI Dashboard
    Dashboard,
    /// Run a plugin command
    Plugin(PluginArgs),
}

#[derive(Parser, Debug)]
pub struct PluginArgs {
    /// Name of the plugin to run
    pub name: String,
    /// Arguments to pass to the plugin
    #[arg(trailing_var_arg = true, allow_hyphen_values = true)]
    pub args: Vec<String>,
}

#[derive(Parser, Debug)]
pub struct SysArgs {
    #[command(subcommand)]
    pub command: SysSubcommands,
}

#[derive(Subcommand, Debug, Serialize, Deserialize)]
pub enum SysSubcommands {
    /// List processes with CPU/Mem usage
    Proc {
        /// Sort by (cpu, mem, pid, name)
        #[arg(short, long, default_value = "cpu")]
        sort: String,
        /// Limit results
        #[arg(short, long)]
        limit: Option<usize>,
    },
    /// Map ports to PIDs
    Port {
        /// Port number to inspect
        port: Option<u16>,
    },
    /// Real-time streaming metrics
    Top {
        /// Update interval in milliseconds
        #[arg(short, long, default_value = "1000")]
        interval: u64,
        /// Keep watching
        #[arg(short, long)]
        watch: bool,
    },
    /// Terminate a process
    Kill {
        /// PID of the process to kill
        pid: u32,
        /// Force kill (SIGKILL)
        #[arg(short, long)]
        force: bool,
    },
}

#[derive(Parser, Debug)]
pub struct MediaArgs {
    #[command(subcommand)]
    pub command: MediaSubcommands,
}

#[derive(Subcommand, Debug, Serialize, Deserialize)]
pub enum MediaSubcommands {
    /// Batch convert images
    ConvertImage {
        /// Input directory or file
        #[arg(short, long)]
        input: String,
        /// Output directory
        #[arg(short, long)]
        output: String,
        /// Output format (webp, jpeg, png)
        #[arg(short = 'F', long = "img-format", default_value = "webp")]
        img_format: String,
        /// Image quality (1-100)
        #[arg(short, long, default_value = "80")]
        quality: u8,
    },
    /// Extract metadata from media files
    ExtractMeta {
        /// Input file
        #[arg(short, long)]
        input: String,
    },
}

#[derive(Parser, Debug)]
pub struct ConvertArgs {
    #[command(subcommand)]
    pub command: ConvertSubcommands,
}

#[derive(Subcommand, Debug, Serialize, Deserialize)]
pub enum ConvertSubcommands {
    /// Convert document formats
    Doc {
        /// Input file
        #[arg(short, long)]
        input: String,
        /// Output file
        #[arg(short, long)]
        output: String,
        /// Output format (txt, md)
        #[arg(short = 'F', long = "doc-format", default_value = "txt")]
        doc_format: String,
    },
}

#[derive(Serialize, Deserialize, Debug, Clone, Copy, PartialEq, Eq, clap::ValueEnum)]
#[serde(rename_all = "lowercase")]
pub enum OutputFormat {
    Pretty,
    Json,
    Csv,
}

pub trait Formattable {
    fn to_json(&self) -> String;
    fn to_csv(&self) -> String;
    fn to_pretty(&self) -> String;
}
