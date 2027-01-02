#!/bin/bash

# 終了処理
cleanup() {
    echo -e "${SHOW_CURSOR}${RESET}"
    clear
    exit 0
}

# 保護エリア計算
calculate_protected_area() {
    local center_row=$((ROWS / 2 - 10))
    local center_col=$((COLS / 2))

    # 保護エリアサイズ（十分な余裕を持たせる）
    local width=85
    local height=28

    PROTECTED_START_ROW=$((center_row - 3))
    PROTECTED_END_ROW=$((center_row + height))
    PROTECTED_START_COL=$((center_col - width/2))
    PROTECTED_END_COL=$((center_col + width/2))

    # 画面サイズ制限
    if [ $PROTECTED_START_COL -lt 2 ]; then
        PROTECTED_START_COL=2
    fi
    if [ $PROTECTED_END_COL -gt $((COLS - 2)) ]; then
        PROTECTED_END_COL=$((COLS - 2))
    fi
    if [ $PROTECTED_START_ROW -lt 2 ]; then
        PROTECTED_START_ROW=2
    fi
    if [ $PROTECTED_END_ROW -gt $((ROWS - 2)) ]; then
        PROTECTED_END_ROW=$((ROWS - 2))
    fi
}

# 保護エリア内かチェック（マージン付き）
is_protected_area() {
    local row=$1
    local col=$2
    local margin=3  # 保護エリアの周囲にマージンを設ける

    if [ $row -ge $((PROTECTED_START_ROW - margin)) ] && 
       [ $row -le $((PROTECTED_END_ROW + margin)) ] && 
       [ $col -ge $((PROTECTED_START_COL - margin)) ] && 
       [ $col -le $((PROTECTED_END_COL + margin)) ]; then
        return 0  # 保護エリア内
    else
        return 1  # 保護エリア外
    fi
}

# 保護エリアを完全にクリア
clear_protected_area() {
    for ((row=$((PROTECTED_START_ROW - 1)); row<=$((PROTECTED_END_ROW + 1)); row++)); do
        printf "\033[%d;%dH" $row $((PROTECTED_START_COL - 1))
        for ((col=$((PROTECTED_START_COL - 1)); col<=$((PROTECTED_END_COL + 1)); col++)); do
            echo -n " "
        done
    done
}
