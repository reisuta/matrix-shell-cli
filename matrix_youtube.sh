#!/bin/bash

# 使用方法: chmod +x matrix_youtube.sh && ./matrix_youtube.sh

# スクリプトのディレクトリを取得
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"

# ライブラリの読み込み
source "$SCRIPT_DIR/lib/colors.sh"
source "$SCRIPT_DIR/lib/config.sh"
source "$SCRIPT_DIR/lib/utils.sh"
source "$SCRIPT_DIR/lib/matrix_effects.sh"
source "$SCRIPT_DIR/lib/display.sh"
source "$SCRIPT_DIR/lib/menu.sh"

# トラップ設定
trap cleanup SIGINT SIGTERM

# 画面クリア＆カーソル非表示
echo -e "${HIDE_CURSOR}${CLEAR}${HOME}"

# 画面サイズ取得
COLS=$(tput cols)
ROWS=$(tput lines)

# コマンドライン引数の処理
HIGHLIGHT_CHAPTER=""
SHOW_DETAIL_MENU=false

# 引数を解析
for arg in "$@"; do
    if [ "$arg" = "-detail" ]; then
        SHOW_DETAIL_MENU=true
    elif [[ "$arg" =~ ^[0-9]+$ ]]; then
        HIGHLIGHT_CHAPTER=$arg
    fi
done

# メイン実行
if [ "$SHOW_DETAIL_MENU" = true ]; then
    # -detail オプションがある場合のみメニューを表示
    startup_menu
else
    # 通常起動（直接アニメーション開始）
    echo -e "${HIDE_CURSOR}"
    main_animation
fi
