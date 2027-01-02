#!/bin/bash

show_video_info() {
    local center_row=$((ROWS / 2 - 8))
    local center_col=$((COLS / 2))

    # 保護エリアを完全にクリア
    clear_protected_area

    # 黒い背景枠を追加で描画（より確実に保護）
    for ((row=$((PROTECTED_START_ROW)); row<=$((PROTECTED_END_ROW)); row++)); do
        printf "\033[%d;%dH" $row $((PROTECTED_START_COL))
        printf "%*s" $((PROTECTED_END_COL - PROTECTED_START_COL + 1)) " "
    done

    # タイトル枠
    printf "\033[%d;%dH" $((center_row - 2)) $((center_col - 35))
    echo -e "${BRED}╔══════════════════════════════════════════════════════════════════════╗${RESET}"

    printf "\033[%d;%dH" $((center_row - 1)) $((center_col - 35))
    echo -e "${BRED}║${RESET}                      ${BWHITE}🎥 VIDEO INFORMATION${RESET}                      ${BRED}║${RESET}"

    printf "\033[%d;%dH" $((center_row)) $((center_col - 35))
    echo -e "${BRED}╚══════════════════════════════════════════════════════════════════════╝${RESET}"

    # 動画タイトル（2行に分けて中央寄せ）
    local title1_length=${#VIDEO_TITLE_LINE1}
    local title1_padding=$(( (70 - title1_length) / 2 ))
    printf "\033[%d;%dH" $((center_row + 2)) $((center_col - 35))
    printf "%${title1_padding}s" ""
    echo -e "${BWHITE}${VIDEO_TITLE_LINE1}${RESET}"

    local title2_length=${#VIDEO_TITLE_LINE2}
    local title2_padding=$(( (70 - title2_length) / 2 ))
    printf "\033[%d;%dH" $((center_row + 3)) $((center_col - 35))
    printf "%${title2_padding}s" ""
    echo -e "${BWHITE}${VIDEO_TITLE_LINE2}${RESET}"

    # チャンネル情報
    printf "\033[%d;%dH" $((center_row + 5)) $((center_col - 18))
    echo -e "${CYAN}チャンネル名: ${WHITE}${CHANNEL_NAME}${RESET}"

    # 目次セクション
    printf "\033[%d;%dH" $((center_row + 7)) $((center_col - 20))
    echo -e "${BRED}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${RESET}"

    printf "\033[%d;%dH" $((center_row + 8)) $((center_col - 4))
    echo -e "${BWHITE}📋 目次${RESET}"

    printf "\033[%d;%dH" $((center_row + 9)) $((center_col - 20))
    echo -e "${BRED}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${RESET}"

    # 章立て表示（番号付き）- 赤い枠の左端に揃える
    local chapter_start=$((center_row + 11))
    local max_chapters=${#CHAPTERS[@]}
    if [ $max_chapters -gt 8 ]; then
        max_chapters=8
    fi

    for ((i=0; i<max_chapters; i++)); do
        local chapter_num=$((i + 1))
        local title="${CHAPTERS[$i]}"

        # 赤い枠の左端（center_col - 20）から始める
        printf "\033[%d;%dH" $((chapter_start + i)) $((center_col - 20))

        # コマンドライン引数で指定された章をハイライト
        if [ ! -z "$HIGHLIGHT_CHAPTER" ] && [ "$HIGHLIGHT_CHAPTER" -eq "$i" ]; then
            echo -e "${BRED}▶${RESET} ${CYAN}${chapter_num}.${RESET} ${YELLOW}${title}${RESET}"
        else
            echo -e "  ${CYAN}${chapter_num}.${RESET} ${WHITE}${title}${RESET}"
        fi
    done
}

update_playing_marker() {
    # コマンドライン引数でハイライトが指定されている場合は、ランダムマーカーは表示しない
    if [ ! -z "$HIGHLIGHT_CHAPTER" ]; then
        return
    fi

    if [ $((RANDOM % 300)) -ne 0 ]; then
        return
    fi

    local center_row=$((ROWS / 2 - 8))
    local center_col=$((COLS / 2))
    local chapter_start=$((center_row + 11))
    local max_chapters=${#CHAPTERS[@]}

    if [ $max_chapters -gt 8 ]; then
        max_chapters=8
    fi

    local playing_chapter=$((RANDOM % max_chapters))

    local saved_cursor=$(tput sc)

    for ((i=0; i<max_chapters; i++)); do
        tput cup $((chapter_start + i)) $((center_col - 20))
        echo -n "  "
    done

    tput cup $((chapter_start + playing_chapter)) $((center_col - 20))
    echo -ne "${BRED}▶${RESET} "

    # カーソル位置を復元
    tput rc
}
