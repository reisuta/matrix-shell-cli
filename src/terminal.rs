//! 端末の準備と後片付け、描画。

use std::io::{self, Write, stdout};

use crossterm::cursor::{Hide, MoveTo, Show};
use crossterm::style::{Attribute, Color, Print, ResetColor, SetAttribute, SetForegroundColor};
use crossterm::terminal::{
    DisableLineWrap, EnableLineWrap, EnterAlternateScreen, LeaveAlternateScreen, disable_raw_mode,
    enable_raw_mode,
};
use crossterm::{execute, queue};
use unicode_width::UnicodeWidthChar;

use crate::background::{CELL_WIDTH, Glow, Rect, Stroke};
use crate::layout::{Panel, Tone};

/// 端末を専用の画面に切り替える。
///
/// この値の持ち主がいなくなると `Drop` が動き、元の画面に戻る。
/// 途中でエラーになって抜けるときも同じなので、戻し忘れが起きない。
pub struct TerminalGuard;

impl TerminalGuard {
    pub fn new() -> io::Result<Self> {
        enable_raw_mode()?;
        // 先に作っておく。次の行で失敗しても、drop で raw モードが解除される
        let guard = Self;
        execute!(stdout(), EnterAlternateScreen, Hide, DisableLineWrap)?;
        Ok(guard)
    }
}

impl Drop for TerminalGuard {
    fn drop(&mut self) {
        // 片付けの途中で失敗しても、できることは無いので無視する
        let _ = execute!(
            stdout(),
            ResetColor,
            EnableLineWrap,
            Show,
            LeaveAlternateScreen
        );
        let _ = disable_raw_mode();
    }
}

/// 題名と目次を中央に描き、背景が入ってはいけない範囲を返す。
pub fn draw_panel(out: &mut impl Write, panel: &Panel, cols: u16, rows: u16) -> io::Result<Rect> {
    let width = to_u16(panel.width);
    let height = to_u16(panel.lines.len());
    let left = cols.saturating_sub(width) / 2;
    let top = rows.saturating_sub(height) / 2;
    let area = with_margin(left, top, width, height, cols, rows);

    let blank = " ".repeat(usize::from(area.width));
    for row in area.top..area.top + area.height {
        queue!(out, MoveTo(area.left, row), Print(&blank))?;
    }

    for (row, line) in (top..rows).zip(&panel.lines) {
        queue!(out, MoveTo(left, row), SetAttribute(Attribute::Bold))?;
        for span in &line.0 {
            queue!(
                out,
                SetForegroundColor(tone_color(span.tone)),
                Print(&span.text)
            )?;
        }
        queue!(out, SetAttribute(Attribute::Reset))?;
    }
    Ok(area)
}

pub fn draw_strokes(out: &mut impl Write, strokes: &[Stroke]) -> io::Result<()> {
    for stroke in strokes {
        queue!(out, MoveTo(stroke.col, stroke.row))?;
        match stroke.glyph {
            Some((glyph, glow)) => {
                queue!(out, SetForegroundColor(glow_color(glow)), Print(glyph))?;
                // 半角文字はマスの残りを空白で埋め、前の全角文字を消す
                if glyph.width().unwrap_or(0) < usize::from(CELL_WIDTH) {
                    queue!(out, Print(' '))?;
                }
            }
            None => queue!(out, Print("  "))?,
        }
    }
    queue!(out, ResetColor)
}

fn with_margin(left: u16, top: u16, width: u16, height: u16, cols: u16, rows: u16) -> Rect {
    let (margin_x, margin_y) = (4, 1);
    let right = left
        .saturating_add(width)
        .saturating_add(margin_x)
        .min(cols);
    let bottom = top
        .saturating_add(height)
        .saturating_add(margin_y)
        .min(rows);
    let left = left.saturating_sub(margin_x);
    let top = top.saturating_sub(margin_y);
    Rect {
        left,
        top,
        width: right.saturating_sub(left),
        height: bottom.saturating_sub(top),
    }
}

fn tone_color(tone: Tone) -> Color {
    match tone {
        Tone::Frame => Color::Red,
        Tone::Strong => Color::White,
        Tone::Accent => Color::DarkCyan,
        Tone::Highlight => Color::Yellow,
    }
}

fn glow_color(glow: Glow) -> Color {
    match glow {
        Glow::Red => Color::Red,
        Glow::Green => Color::Green,
        Glow::Dim => Color::DarkGrey,
        Glow::Faint => Color::AnsiValue(236),
    }
}

fn to_u16(value: usize) -> u16 {
    u16::try_from(value).unwrap_or(u16::MAX)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn margin_is_clipped_to_the_screen() {
        assert_eq!(
            with_margin(2, 0, 76, 24, 80, 24),
            Rect {
                left: 0,
                top: 0,
                width: 80,
                height: 24
            }
        );
    }
}
