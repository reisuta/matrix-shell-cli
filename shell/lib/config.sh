#!/bin/bash

VIDEO_TITLE_LINE1="【2025年改訂版Vim/Neovim超入門】"
VIDEO_TITLE_LINE2="VimとNeovimの違い7選を徹底解説"
CHANNEL_NAME="フルスタックLinuxプログラミング"
VIDEO_DURATION="47:00"
VIEWS="12,345"
LIKES="1,234"

# 目次データを読み込み
declare -a CHAPTERS=()
if [ -f "$SCRIPT_DIR/data/default_chapters.txt" ]; then
    while IFS= read -r line; do
        [ ! -z "$line" ] && CHAPTERS+=("$line")
    done < "$SCRIPT_DIR/data/default_chapters.txt"
else
    # ファイルが見つからない場合のデフォルト
    CHAPTERS=(
        "イントロダクション"
        "プラグインマネージャーの導入"
        "必須プラグイン：NERDTreeの完全解説"
        "Vim系プラグイン詳細解説"
        "Neovim系プラグイン詳細解説"
        "プラグインの選び方と実践的な使い分け"
    )
fi

# Matrix文字セット（日本語＋英数字＋記号）
MATRIX_CHARS="01アイウエオカキクケコサシスセソタチツテトナニヌネノハヒフヘホマミムメモヤユヨラリルレロワヲンabcdefghijklmnopqrstuvwxyzABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789!@#$%^&*()_+-=[]{}|;:,.<>?"

# 保護エリア定義（タイトル・目次エリア）
PROTECTED_START_ROW=0
PROTECTED_END_ROW=0
PROTECTED_START_COL=0
PROTECTED_END_COL=0
