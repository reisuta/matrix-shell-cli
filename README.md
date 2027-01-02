# matrix-shell-cli

動画の題名・チャンネル名・目次を、マトリックス風の背景の上に表示するターミナルツールです。Rust で書いています。

*A terminal tool that shows a video title and table of contents over a Matrix-style background. Full-width (CJK) text is aligned correctly.*

<img width="1875" height="948" alt="題名と目次を中央に、マトリックス風の文字を周囲に表示した画面" src="https://github.com/user-attachments/assets/f69db74e-13ee-4d0b-acc9-18524414ec8a" />

（画像は以前のシェルスクリプト版です）

## 特徴

- 日本語の幅を計算して、題名と枠をそろえる
- 端末の大きさを変えると、その場で配置し直す
- 目次が画面に入りきらないときは、残りの数を表示する
- キー操作で、いま話している章を強調できる
- 終了すると、元の画面に戻る

## インストール

[Rust](https://www.rust-lang.org/ja/tools/install) 1.85 以降が必要です。

```bash
cargo install --git https://github.com/reisuta/matrix-shell-cli
```

## 使い方

```bash
# サンプルを表示
matrix-shell-cli

# 設定ファイルの内容を表示
matrix-shell-cli video.toml

# 3 番目の章を強調して始める
matrix-shell-cli video.toml --highlight 3

# 設定ファイルを使わずに指定する（chapters.txt は 1 行に 1 章）
matrix-shell-cli --title "題名の1行目" --title "題名の2行目" --channel "チャンネル名" --chapters chapters.txt

# アニメーションせず、文字だけで出力する
matrix-shell-cli video.toml --print
```

すべてのオプションは `matrix-shell-cli --help` で確認できます。

### キー操作

| キー | 動作 |
|---|---|
| `j` / `↓` | 次の章を強調 |
| `k` / `↑` | 前の章を強調 |
| `q` / `Esc` / `Ctrl+C` | 終了 |

### 設定ファイル

```toml
title = ["題名の1行目", "題名の2行目"]
channel = "チャンネル名"
chapters = ["はじめに", "本編", "まとめ"]

# 見出しの文字。省略できる
[labels]
heading = "VIDEO INFORMATION"
channel = "チャンネル名"
chapters = "目次"
```

全体の例は [examples/sample.toml](examples/sample.toml) にあります。

## 開発

```bash
cargo run -- examples/sample.toml
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

| ファイル | 役割 |
|---|---|
| `src/main.rs` | 引数の解釈 |
| `src/config.rs` | 設定ファイルと目次の読み込み |
| `src/layout.rs` | 題名と目次の配置、全角の幅の計算 |
| `src/background.rs` | 背景に描く文字の決定 |
| `src/terminal.rs` | 端末の準備・後片付け・描画 |
| `src/app.rs` | 画面の更新とキー操作 |

不具合の報告や提案は [Issues](https://github.com/reisuta/matrix-shell-cli/issues) へどうぞ。

## シェルスクリプト版

書き換える前の版は [shell/](shell/) に残しています。

## ライセンス

[MIT](LICENSE)
