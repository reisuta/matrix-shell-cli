#!/bin/bash

animate_matrix_background() {
    local updates=$((ROWS * COLS / 33))
    if [ $updates -gt 50 ]; then
        updates=50  # 最大更新数を制限
    fi

    for ((i=0; i<updates; i++)); do
        local row=$((RANDOM % (ROWS - 1) + 1))
        local col=$((RANDOM % (COLS - 1) + 1))

        # 画面境界チェック
        if [ $row -ge $ROWS ] || [ $col -ge $COLS ]; then
            continue
        fi

        # 保護エリア内はスキップ
        if is_protected_area $row $col; then
            continue
        fi

        # 描画する文字と色を決定
        local action=$((RANDOM % 100))

        printf "\033[%d;%dH" $row $col

        if [ $action -lt 25 ]; then
            # 新しい明るい文字
            local char="${MATRIX_CHARS:$((RANDOM % ${#MATRIX_CHARS})):1}"
            if [ $((RANDOM % 2)) -eq 0 ]; then
                echo -ne "${BRED}${char}${RESET}"
            else
                echo -ne "${BGREEN}${char}${RESET}"
            fi
        elif [ $action -lt 50 ]; then
            # 薄い文字
            local char="${MATRIX_CHARS:$((RANDOM % ${#MATRIX_CHARS})):1}"
            echo -ne "${DGRAY}${char}${RESET}"
        elif [ $action -lt 70 ]; then
            # より薄い文字
            local char="${MATRIX_CHARS:$((RANDOM % ${#MATRIX_CHARS})):1}"
            echo -ne "${BLACK}${char}${RESET}"
        else
            # 空白（文字を消す）
            echo -ne " "
        fi
    done
}

# 初期Matrix背景を描画（軽量版）
init_matrix_background() {
    # 初期状態では少なめの文字を配置
    for ((i=0; i<200; i++)); do
        local row=$((RANDOM % (ROWS - 1) + 1))
        local col=$((RANDOM % (COLS - 1) + 1))

        # 画面境界チェック
        if [ $row -ge $ROWS ] || [ $col -ge $COLS ]; then
            continue
        fi

        # 保護エリア内はスキップ
        if is_protected_area $row $col; then
            continue
        fi

        local char="${MATRIX_CHARS:$((RANDOM % ${#MATRIX_CHARS})):1}"
        printf "\033[%d;%dH" $row $col

        # ランダムな明るさで表示
        local brightness=$((RANDOM % 4))
        case $brightness in
            0) echo -ne "${BRED}${char}${RESET}" ;;
            1) echo -ne "${BGREEN}${char}${RESET}" ;;
            2) echo -ne "${DGRAY}${char}${RESET}" ;;
            3) echo -ne "${BLACK}${char}${RESET}" ;;
        esac
    done
}

# メインアニメーションループ
main_animation() {
    local frame=0

    # 初期化
    calculate_protected_area

    # 画面クリア
    echo -e "${CLEAR}${HOME}"

    # 初期Matrix背景を描画（軽量）
    init_matrix_background

    # 動画情報を表示（最初に1回だけ）
    show_video_info

    while true; do
        # Matrix背景アニメーション（保護エリア外のみ）
        animate_matrix_background

        # 再生マーカー更新を無効化（ズレ防止）
        # update_playing_marker
        #
        # フレームカウンタ更新
        frame=$((frame + 1))

        # アニメーション速度調整（安定性重視）
        sleep 0.1

        # デモ用の実行時間制限
        if [ $frame -gt 10000 ]; then
            echo -e "${SHOW_CURSOR}${RESET}"
            echo -e "\n${BGREEN}Demo completed. Press any key to exit...${RESET}"
            read -n 1
            break
        fi
    done
}
