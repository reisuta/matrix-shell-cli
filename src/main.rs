mod app;
mod background;
mod config;
mod layout;
mod terminal;

use std::io::{IsTerminal, stdout};
use std::path::PathBuf;

use anyhow::{Result, bail};
use clap::Parser;

use crate::config::{Config, load_chapters};
use crate::layout::Panel;

/// 動画の題名と目次を、マトリックス風の背景の上に表示する
#[derive(Debug, Parser)]
#[command(version, about)]
struct Args {
    /// 設定ファイル（TOML）。何も指定しなければサンプルを表示する
    config: Option<PathBuf>,

    /// 題名。2 行にするときは 2 回書く
    #[arg(short, long, value_name = "TEXT")]
    title: Vec<String>,

    /// チャンネル名
    #[arg(short, long, value_name = "TEXT")]
    channel: Option<String>,

    /// 目次のテキストファイル（1 行に 1 章）
    #[arg(short = 'f', long, value_name = "FILE")]
    chapters: Option<PathBuf>,

    /// 最初に強調する章の番号（1 から）
    #[arg(short = 'n', long, value_name = "N")]
    highlight: Option<usize>,

    /// 背景の乱数の種。同じ値なら同じ絵になる
    #[arg(long, value_name = "N")]
    seed: Option<u64>,

    /// アニメーションせず、題名と目次を文字だけで出力する
    #[arg(long)]
    print: bool,
}

fn main() -> Result<()> {
    let args = Args::parse();
    let config = build_config(&args)?.sanitized();
    let highlight = check_highlight(args.highlight, config.chapters.len())?;

    if args.print {
        for line in Panel::build(&config, highlight, 80, usize::MAX).lines {
            println!("{}", line.plain().trim_end());
        }
        return Ok(());
    }
    if !stdout().is_terminal() {
        bail!("出力先が端末ではありません。文字だけで出力するには --print を付けてください");
    }
    app::run(config, highlight, args.seed)
}

/// 設定ファイルを読み、引数で指定された項目だけを上書きする。
fn build_config(args: &Args) -> Result<Config> {
    let has_overrides = !args.title.is_empty() || args.channel.is_some() || args.chapters.is_some();
    let mut config = match &args.config {
        Some(path) => Config::load(path)?,
        None if has_overrides => Config::default(),
        None => Config::sample()?,
    };

    if !args.title.is_empty() {
        config.title = args.title.clone();
    }
    if let Some(channel) = &args.channel {
        config.channel = Some(channel.clone());
    }
    if let Some(path) = &args.chapters {
        config.chapters = load_chapters(path)?;
    }
    Ok(config)
}

/// 1 から数える章番号を、0 から数える位置に直す。
fn check_highlight(number: Option<usize>, total: usize) -> Result<Option<usize>> {
    match number {
        None => Ok(None),
        Some(n) if (1..=total).contains(&n) => Ok(Some(n - 1)),
        Some(n) => bail!("章の番号 {n} はありません（章は {total} 個）"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use clap::CommandFactory;

    #[test]
    fn arguments_are_well_formed() {
        Args::command().debug_assert();
    }

    #[test]
    fn highlight_is_one_based() {
        assert_eq!(check_highlight(Some(1), 3).unwrap(), Some(0));
        assert_eq!(check_highlight(None, 3).unwrap(), None);
        assert!(check_highlight(Some(0), 3).is_err());
        assert!(check_highlight(Some(4), 3).is_err());
    }

    #[test]
    fn arguments_replace_the_sample() {
        let args = Args::parse_from(["matrix-shell-cli", "--title", "A", "--title", "B"]);
        let config = build_config(&args).unwrap();
        assert_eq!(config.title, ["A", "B"]);
        assert!(config.chapters.is_empty());
    }
}
