use std::{path::PathBuf, process::exit, str::FromStr, time::SystemTime};

use clap::Parser;
use featherbot::{Bot, config::Config};
use fern::Dispatch;
use log::{LevelFilter, error, info, warn};
use owo_colors::{CssColors, OwoColorize, Stream::Stdout, Style, Styled};

#[derive(Parser, Debug)]
#[command(version, about)]
struct Cli {
    /// Load environment from provided path to .env file
    #[arg(long)]
    env_file: Option<PathBuf>,
    /// Path to file where logs will be written. May not exist, must not be a directory.
    #[arg(long)]
    log_file: Option<PathBuf>,
    /// Omit colors in stdout logs. Colors are automatically omitted if no tty attached.
    #[arg(long)]
    no_colors: bool,
}

#[tokio::main]
async fn main() {
    let cli = Cli::parse();

    if let Some(env_file) = cli.env_file {
        dotenv::from_path(&env_file).unwrap_or_else(|err| {
            warn!(
                "Failed to load {} as env file: {}",
                env_file
                    .to_string_lossy()
                    .if_supports_color(Stdout, |text| text.cyan()),
                err.if_supports_color(Stdout, |text| text.red())
            )
        });
    }

    owo_colors::set_override(!cli.no_colors);

    setup_logger(&cli.log_file).unwrap_or_else(|err| {
        eprintln!(
            "[{}] {} [log-file: {}]",
            "FATAL".if_supports_color(Stdout, |text| text.color(CssColors::Red)),
            err,
            cli.log_file
                .map(|log_file| log_file.to_string_lossy().to_string())
                .unwrap_or("None".to_string())
                .if_supports_color(Stdout, |text| text.cyan()),
        );
        exit(1);
    });

    info!("{} v{}", env!("CARGO_PKG_NAME"), env!("CARGO_PKG_VERSION"));

    let config = Config::default();

    let token = std::env::var("DISCORD_TOKEN").unwrap_or_else(|err| {
        error!(
            "[{}] Failed to read {} from environment: {}",
            "FATAL".if_supports_color(Stdout, |text| text.color(CssColors::Red)),
            "DISCORD_TOKEN".if_supports_color(Stdout, |text| text.cyan()),
            err.if_supports_color(Stdout, |text| text.bright_red()),
        );
        exit(1);
    });

    let bot = Bot::new(token, config);
    bot.start().await;
}

fn setup_logger(log_file: &Option<PathBuf>) -> Result<(), fern::InitError> {
    let crate_log_level = std::env::var("CRATE_LOG_LEVEL")
        .ok()
        .map(|level_string| LevelFilter::from_str(&level_string).ok())
        .flatten()
        .unwrap_or(LevelFilter::Info);

    let lib_log_level = std::env::var("LIB_LOG_LEVEL")
        .ok()
        .map(|level_string| LevelFilter::from_str(&level_string).ok())
        .flatten()
        .unwrap_or(LevelFilter::Error);

    fn colorize_log_level<'a>(level: log::Level, level_text: &String) -> Styled<&String> {
        match level {
            log::Level::Error => level_text.style(Style::new().red().bold()),
            log::Level::Warn => level_text.style(Style::new().yellow().bold()),
            log::Level::Info => level_text.style(Style::new().blue().bold()),
            log::Level::Debug => level_text.style(Style::new().cyan().bold()),
            log::Level::Trace => level_text.style(Style::new().bright_cyan().bold()),
        }
    }

    let mut dispatch = Dispatch::new()
        .format(|out, message, record| {
            let crate_str = if !record.target().contains(env!("CARGO_CRATE_NAME")) {
                format!(" {}]", record.target())
            } else {
                "]".to_string()
            };
            out.finish(format_args!(
                "[{} {}{} {}",
                humantime::format_rfc3339_seconds(SystemTime::now())
                    .to_string()
                    .if_supports_color(Stdout, |text| text.purple()),
                record
                    .level()
                    .to_string()
                    .if_supports_color(Stdout, |text| colorize_log_level(record.level(), &text)),
                crate_str,
                message
            ))
        })
        .level_for(env!("CARGO_CRATE_NAME"), crate_log_level)
        .level(lib_log_level)
        .chain(std::io::stdout());

    if let Some(log_file) = log_file {
        dispatch = dispatch.chain(fern::log_file(log_file)?);
    }
    dispatch.apply()?;

    Ok(())
}
