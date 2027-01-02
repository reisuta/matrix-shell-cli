//! マトリックス風の背景。どこに何を描くかだけを決める。

use fastrand::Rng;

const GLYPHS: &str = "アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲンabcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()_+-=[]{}|;:,.<>?";

/// 背景は 2 桁を 1 マスとして扱う。全角文字が半分だけ上書きされるのを防ぐため。
pub const CELL_WIDTH: u16 = 2;

const MAX_STROKES_PER_TICK: u32 = 50;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Glow {
    Red,
    Green,
    Dim,
    Faint,
}

/// 1 マス分の書き込み。`glyph` が `None` なら消す。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Stroke {
    pub col: u16,
    pub row: u16,
    pub glyph: Option<(char, Glow)>,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct Rect {
    pub left: u16,
    pub top: u16,
    pub width: u16,
    pub height: u16,
}

impl Rect {
    fn overlaps_cell(&self, col: u16, row: u16) -> bool {
        let right = self.left.saturating_add(self.width);
        let bottom = self.top.saturating_add(self.height);
        row >= self.top && row < bottom && col < right && col + CELL_WIDTH > self.left
    }
}

pub struct Background {
    rng: Rng,
    glyphs: Vec<char>,
}

impl Background {
    pub fn new(seed: Option<u64>) -> Self {
        Self {
            rng: seed.map_or_else(Rng::new, Rng::with_seed),
            glyphs: GLYPHS.chars().collect(),
        }
    }

    /// 最初の 1 画面分。
    pub fn fill(&mut self, cols: u16, rows: u16, keep_out: Rect) -> Vec<Stroke> {
        self.strokes(cell_count(cols, rows) / 4, cols, rows, keep_out)
    }

    /// 1 回の更新で書き換える分。
    pub fn tick(&mut self, cols: u16, rows: u16, keep_out: Rect) -> Vec<Stroke> {
        let count = (cell_count(cols, rows) / 16).clamp(1, MAX_STROKES_PER_TICK);
        self.strokes(count, cols, rows, keep_out)
    }

    fn strokes(&mut self, count: u32, cols: u16, rows: u16, keep_out: Rect) -> Vec<Stroke> {
        (0..count)
            .filter_map(|_| self.stroke(cols, rows, keep_out))
            .collect()
    }

    fn stroke(&mut self, cols: u16, rows: u16, keep_out: Rect) -> Option<Stroke> {
        let cells = cols / CELL_WIDTH;
        if cells == 0 || rows == 0 {
            return None;
        }
        let col = self.rng.u16(0..cells) * CELL_WIDTH;
        let row = self.rng.u16(0..rows);
        if keep_out.overlaps_cell(col, row) {
            return None;
        }

        let glow = match self.rng.u8(0..100) {
            0..=12 => Some(Glow::Red),
            13..=24 => Some(Glow::Green),
            25..=49 => Some(Glow::Dim),
            50..=69 => Some(Glow::Faint),
            _ => None,
        };
        let glyph = glow.map(|glow| (self.glyphs[self.rng.usize(0..self.glyphs.len())], glow));
        Some(Stroke { col, row, glyph })
    }
}

fn cell_count(cols: u16, rows: u16) -> u32 {
    u32::from(cols / CELL_WIDTH) * u32::from(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    const KEEP_OUT: Rect = Rect {
        left: 21,
        top: 5,
        width: 40,
        height: 10,
    };

    #[test]
    fn strokes_stay_on_screen_and_out_of_the_panel() {
        let mut background = Background::new(Some(1));
        for _ in 0..200 {
            for stroke in background.tick(81, 24, KEEP_OUT) {
                assert!(stroke.col + CELL_WIDTH <= 81);
                assert!(stroke.row < 24);
                assert!(!KEEP_OUT.overlaps_cell(stroke.col, stroke.row));
            }
        }
    }

    #[test]
    fn a_cell_touching_the_left_edge_overlaps() {
        assert!(!KEEP_OUT.overlaps_cell(18, 5));
        assert!(KEEP_OUT.overlaps_cell(20, 5)); // 20〜21 桁目を使うので、21 桁目に触れる
        assert!(KEEP_OUT.overlaps_cell(60, 14));
        assert!(!KEEP_OUT.overlaps_cell(62, 14));
        assert!(!KEEP_OUT.overlaps_cell(30, 15));
    }

    #[test]
    fn same_seed_gives_the_same_picture() {
        let mut a = Background::new(Some(42));
        let mut b = Background::new(Some(42));
        assert_eq!(a.fill(80, 24, KEEP_OUT), b.fill(80, 24, KEEP_OUT));
    }

    #[test]
    fn tiny_terminal_does_not_panic() {
        let mut background = Background::new(Some(1));
        assert!(background.tick(0, 0, Rect::default()).is_empty());
        assert!(background.tick(1, 1, Rect::default()).is_empty());
    }
}
