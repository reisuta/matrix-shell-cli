//! 表示する内容（題名・チャンネル名・目次）の読み込み。

use std::fs;
use std::path::Path;

use anyhow::{Context, Result};
use serde::Deserialize;

const SAMPLE: &str = include_str!("../examples/sample.toml");

#[derive(Debug, Clone, Default, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Config {
    pub title: Vec<String>,
    pub channel: Option<String>,
    pub chapters: Vec<String>,
    pub labels: Labels,
}

#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Labels {
    pub heading: String,
    pub channel: String,
    pub chapters: String,
}

impl Default for Labels {
    fn default() -> Self {
        Self {
            heading: "VIDEO INFORMATION".to_string(),
            channel: "チャンネル名".to_string(),
            chapters: "目次".to_string(),
        }
    }
}

impl Config {
    pub fn load(path: &Path) -> Result<Self> {
        let text = fs::read_to_string(path)
            .with_context(|| format!("設定ファイルを読めません: {}", path.display()))?;
        Self::parse(&text)
            .with_context(|| format!("設定ファイルの書き方に誤りがあります: {}", path.display()))
    }

    pub fn sample() -> Result<Self> {
        Self::parse(SAMPLE).context("組み込みのサンプルを読めません")
    }

    fn parse(text: &str) -> Result<Self> {
        Ok(toml::from_str(text)?)
    }

    /// 制御文字を取り除く。ファイルに紛れたエスケープシーケンスで端末を操作されないようにする。
    pub fn sanitized(self) -> Self {
        Self {
            title: self.title.iter().map(|s| strip_control(s)).collect(),
            channel: self.channel.as_deref().map(strip_control),
            chapters: self.chapters.iter().map(|s| strip_control(s)).collect(),
            labels: Labels {
                heading: strip_control(&self.labels.heading),
                channel: strip_control(&self.labels.channel),
                chapters: strip_control(&self.labels.chapters),
            },
        }
    }
}

/// 1 行に 1 章を書いたテキストファイルを読む。
pub fn load_chapters(path: &Path) -> Result<Vec<String>> {
    let text = fs::read_to_string(path)
        .with_context(|| format!("目次ファイルを読めません: {}", path.display()))?;
    Ok(parse_chapters(&text))
}

fn parse_chapters(text: &str) -> Vec<String> {
    text.lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .map(str::to_string)
        .collect()
}

fn strip_control(text: &str) -> String {
    text.chars().filter(|c| !c.is_control()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sample_is_valid() {
        let config = Config::sample().unwrap();
        assert_eq!(config.title.len(), 2);
        assert_eq!(config.chapters.len(), 11);
    }

    #[test]
    fn omitted_fields_use_defaults() {
        let config = Config::parse(r#"title = ["hello"]"#).unwrap();
        assert_eq!(config.channel, None);
        assert!(config.chapters.is_empty());
        assert_eq!(config.labels, Labels::default());
    }

    #[test]
    fn unknown_field_is_an_error() {
        assert!(Config::parse(r#"titel = ["typo"]"#).is_err());
    }

    #[test]
    fn blank_lines_in_chapters_are_skipped() {
        assert_eq!(
            parse_chapters("はじめに\n\n  本編  \r\nまとめ\n"),
            ["はじめに", "本編", "まとめ"]
        );
    }

    #[test]
    fn control_characters_are_removed() {
        let config = Config {
            title: vec!["a\u{1b}[2Jb".to_string()],
            ..Config::default()
        };
        assert_eq!(config.sanitized().title, ["a[2Jb"]);
    }
}
