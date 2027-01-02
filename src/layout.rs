//! 題名と目次の配置。端末には触らず、表示する行だけを組み立てる。

use std::ops::Range;

use unicode_width::{UnicodeWidthChar, UnicodeWidthStr};

use crate::config::Config;

const MAX_WIDTH: usize = 72;
const MIN_WIDTH: usize = 20;
const RULE_WIDTH: usize = 36;

/// 文字の役割。実際の色は描画する側が決める。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Tone {
    Frame,
    Strong,
    Accent,
    Highlight,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Span {
    pub text: String,
    pub tone: Tone,
}

impl Span {
    fn new(text: impl Into<String>, tone: Tone) -> Self {
        Self {
            text: text.into(),
            tone,
        }
    }
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Line(pub Vec<Span>);

impl Line {
    pub fn plain(&self) -> String {
        self.0.iter().map(|span| span.text.as_str()).collect()
    }
}

#[derive(Debug)]
pub struct Panel {
    pub lines: Vec<Line>,
    pub width: usize,
}

impl Panel {
    /// `cols` × `rows` の端末に収まるように組み立てる。`highlight` は 0 から数える。
    pub fn build(config: &Config, highlight: Option<usize>, cols: usize, rows: usize) -> Self {
        let width = cols.saturating_sub(4).clamp(MIN_WIDTH, MAX_WIDTH);
        let mut lines = heading(&config.labels.heading, width);

        if !config.title.is_empty() {
            lines.push(Line::default());
            for title in &config.title {
                lines.push(centered(title, width, Tone::Strong));
            }
        }

        if let Some(channel) = &config.channel {
            lines.push(Line::default());
            lines.push(labeled(&config.labels.channel, channel, width));
        }

        if !config.chapters.is_empty() {
            let rule = "━".repeat(RULE_WIDTH.min(width));
            lines.push(Line::default());
            lines.push(centered(&rule, width, Tone::Frame));
            lines.push(centered(&config.labels.chapters, width, Tone::Strong));
            lines.push(centered(&rule, width, Tone::Frame));
            lines.push(Line::default());

            let capacity = rows.saturating_sub(lines.len() + 2).max(1);
            lines.extend(chapter_lines(&config.chapters, highlight, width, capacity));
        }

        Self { lines, width }
    }
}

fn heading(text: &str, width: usize) -> Vec<Line> {
    let inner = width - 2;
    let text = truncate(text, inner);
    let space = inner - text.width();
    let left = space / 2;
    let bar = "═".repeat(inner);

    vec![
        Line(vec![Span::new(format!("╔{bar}╗"), Tone::Frame)]),
        Line(vec![
            Span::new(format!("║{}", " ".repeat(left)), Tone::Frame),
            Span::new(text, Tone::Strong),
            Span::new(format!("{}║", " ".repeat(space - left)), Tone::Frame),
        ]),
        Line(vec![Span::new(format!("╚{bar}╝"), Tone::Frame)]),
    ]
}

fn centered(text: &str, width: usize, tone: Tone) -> Line {
    let text = truncate(text, width);
    let left = (width - text.width()) / 2;
    Line(vec![Span::new(format!("{}{text}", " ".repeat(left)), tone)])
}

fn labeled(label: &str, value: &str, width: usize) -> Line {
    let label = truncate(&format!("{label}: "), width);
    let value = truncate(value, width - label.width());
    let left = (width - label.width() - value.width()) / 2;
    Line(vec![
        Span::new(format!("{}{label}", " ".repeat(left)), Tone::Accent),
        Span::new(value, Tone::Strong),
    ])
}

fn chapter_lines(
    chapters: &[String],
    highlight: Option<usize>,
    width: usize,
    capacity: usize,
) -> Vec<Line> {
    let digits = chapters.len().to_string().len();
    let prefix_width = 2 + digits + 2; // 印 + 番号 + 「. 」
    let titles: Vec<String> = chapters
        .iter()
        .map(|title| truncate(title, width.saturating_sub(prefix_width)))
        .collect();

    // 基本は罫線の左端にそろえ、長い章があるときだけ全体を中央に寄せる
    let longest = titles.iter().map(|t| t.width()).max().unwrap_or(0);
    let block_width = (prefix_width + longest).max(RULE_WIDTH.min(width));
    let indent = " ".repeat(width.saturating_sub(block_width) / 2);

    let range = visible_range(chapters.len(), capacity, highlight);
    let hidden = chapters.len() - range.len();

    let mut lines: Vec<Line> = range
        .map(|i| {
            let selected = highlight == Some(i);
            let (mark, tone) = if selected {
                ("▶ ", Tone::Highlight)
            } else {
                ("  ", Tone::Strong)
            };
            Line(vec![
                Span::new(format!("{indent}{mark}"), Tone::Frame),
                Span::new(format!("{:>digits$}. ", i + 1), Tone::Accent),
                Span::new(titles[i].clone(), tone),
            ])
        })
        .collect();

    if hidden > 0 {
        lines.push(Line(vec![Span::new(
            format!("{indent}  … +{hidden}"),
            Tone::Accent,
        )]));
    }
    lines
}

/// 画面に出す章の範囲。入りきらないときは「… +N」の 1 行を残し、選んだ章が見える位置にずらす。
fn visible_range(total: usize, capacity: usize, highlight: Option<usize>) -> Range<usize> {
    if total <= capacity {
        return 0..total;
    }
    let shown = capacity.saturating_sub(1).max(1);
    let start = highlight
        .unwrap_or(0)
        .saturating_sub(shown / 2)
        .min(total - shown);
    start..start + shown
}

/// 表示幅が `max` を超える文字列を切り詰め、末尾を「…」にする。全角は 2 桁と数える。
fn truncate(text: &str, max: usize) -> String {
    if text.width() <= max {
        return text.to_string();
    }
    if max == 0 {
        return String::new();
    }

    let mut result = String::new();
    let mut used = 0;
    for c in text.chars() {
        let w = c.width().unwrap_or(0);
        if used + w > max - 1 {
            break;
        }
        result.push(c);
        used += w;
    }
    result.push('…');
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    fn config(chapters: usize) -> Config {
        Config {
            title: vec!["VimとNeovimの違い".to_string()],
            channel: Some("チャンネル".to_string()),
            chapters: (1..=chapters).map(|n| format!("章{n}")).collect(),
            ..Config::default()
        }
    }

    #[test]
    fn truncate_counts_full_width_as_two() {
        assert_eq!(truncate("あいう", 6), "あいう");
        assert_eq!(truncate("あいう", 5), "あい…");
        assert_eq!(truncate("あいう", 4), "あ…");
        assert_eq!(truncate("abc", 0), "");
    }

    #[test]
    fn heading_lines_have_the_same_width() {
        for line in heading("VIDEO INFORMATION", 72) {
            assert_eq!(line.plain().width(), 72);
        }
    }

    #[test]
    fn full_width_text_is_centered() {
        // 幅 10 の中央に 4 桁の文字 → 左の空きは 3
        assert_eq!(centered("目次", 10, Tone::Strong).plain(), "   目次");
    }

    #[test]
    fn all_chapters_are_shown_when_they_fit() {
        let text = plain(&Panel::build(&config(12), None, 120, 60));
        assert!(text.contains("12. 章12"));
        assert!(!text.contains("… +"));
    }

    #[test]
    fn hidden_chapters_are_counted() {
        let panel = Panel::build(&config(30), None, 120, 24);
        assert!(panel.lines.len() <= 24);
        assert!(plain(&panel).contains("… +"));
    }

    #[test]
    fn highlighted_chapter_is_always_visible() {
        for selected in 0..30 {
            let range = visible_range(30, 8, Some(selected));
            assert_eq!(range.len(), 7);
            assert!(range.contains(&selected));
        }
    }

    #[test]
    fn lines_never_exceed_the_panel() {
        let mut long = config(3);
        long.title = vec!["とても長い題名".repeat(20)];
        long.channel = Some("長いチャンネル名".repeat(20));
        long.chapters[1] = "長い章の名前".repeat(20);
        for cols in [1, 20, 40, 80, 200] {
            let panel = Panel::build(&long, Some(1), cols, 30);
            for line in &panel.lines {
                assert!(line.plain().width() <= panel.width);
            }
        }
    }

    fn plain(panel: &Panel) -> String {
        let lines: Vec<String> = panel.lines.iter().map(Line::plain).collect();
        lines.join("\n")
    }
}
