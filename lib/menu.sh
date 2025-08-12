#!/bin/bash

customize_video() {
    echo -e "${CLEAR}${HOME}${SHOW_CURSOR}"
    echo -e "${BRED}=== VIDEO INFORMATION SETUP ===${RESET}"
    echo

    echo -n -e "${CYAN}Enter video title (line 1): ${RESET}"
    read -r custom_title1
    if [ ! -z "$custom_title1" ]; then
        VIDEO_TITLE_LINE1="$custom_title1"
    fi

    echo -n -e "${CYAN}Enter video title (line 2): ${RESET}"
    read -r custom_title2
    if [ ! -z "$custom_title2" ]; then
        VIDEO_TITLE_LINE2="$custom_title2"
    fi

    echo -n -e "${CYAN}Enter channel name: ${RESET}"
    read -r custom_channel
    if [ ! -z "$custom_channel" ]; then
        CHANNEL_NAME="$custom_channel"
    fi

    echo -e "${BGREEN}Video information updated!${RESET}"
    sleep 1
    echo -e "${HIDE_CURSOR}"
}

# 目次カスタマイズ
customize_chapters() {
    echo -e "${CLEAR}${HOME}${SHOW_CURSOR}"
    echo -e "${BRED}=== TABLE OF CONTENTS SETUP ===${RESET}"
    echo
    echo -e "${YELLOW}Current chapters:${RESET}"

    for ((i=0; i<${#CHAPTERS[@]}; i++)); do
        echo -e "${GRAY}$((i+1)). ${WHITE}${CHAPTERS[$i]}${RESET}"
    done

    echo
    echo -e "${BCYAN}Options:${RESET}"
    echo -e "${WHITE}1) Add new chapter${RESET}"
    echo -e "${WHITE}2) Edit existing chapter${RESET}"
    echo -e "${WHITE}3) Delete chapter${RESET}"
    echo -e "${WHITE}4) Clear all chapters${RESET}"
    echo -e "${WHITE}5) Back to main menu${RESET}"

    echo -n -e "${BGREEN}Choose option [1-5]: ${RESET}"
    read -n 1 choice
    echo

    case $choice in
        1)
            echo -n -e "${CYAN}Enter chapter title: ${RESET}"
            read -r title
            if [ ! -z "$title" ]; then
                CHAPTERS+=("${title}")
                echo -e "${BGREEN}Chapter added!${RESET}"
            fi
            sleep 1
            customize_chapters
            ;;
        2)
            echo -n -e "${CYAN}Enter chapter number to edit [1-${#CHAPTERS[@]}]: ${RESET}"
            read -r num
            if [ "$num" -ge 1 ] && [ "$num" -le "${#CHAPTERS[@]}" ]; then
                local index=$((num - 1))
                echo -n -e "${CYAN}Enter new chapter title: ${RESET}"
                read -r title
                if [ ! -z "$title" ]; then
                    CHAPTERS[$index]="${title}"
                    echo -e "${BGREEN}Chapter updated!${RESET}"
                fi
            fi
            sleep 1
            customize_chapters
            ;;
        3)
            echo -n -e "${CYAN}Enter chapter number to delete [1-${#CHAPTERS[@]}]: ${RESET}"
            read -r num
            if [ "$num" -ge 1 ] && [ "$num" -le "${#CHAPTERS[@]}" ]; then
                local index=$((num - 1))
                unset CHAPTERS[$index]
                CHAPTERS=("${CHAPTERS[@]}")
                echo -e "${BGREEN}Chapter deleted!${RESET}"
            fi
            sleep 1
            customize_chapters
            ;;
        4)
            CHAPTERS=()
            echo -e "${BGREEN}All chapters cleared!${RESET}"
            sleep 1
            customize_chapters
            ;;
        5)
            echo -e "${HIDE_CURSOR}"
            return
            ;;
        *)
            customize_chapters
            ;;
    esac
}

# スタートアップメニュー
startup_menu() {
    echo -e "${CLEAR}${HOME}${SHOW_CURSOR}"
    echo -e "${BRED}"
    cat << 'EOF'
    ╔════════════════════════════════════════════════════════════════╗
    ║                  🎬 MATRIX YOUTUBE TERMINAL                    ║
    ║                     Matrix Background Effect                    ║
    ╚════════════════════════════════════════════════════════════════╝
EOF
    echo -e "${RESET}"

    echo -e "${WHITE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${RESET}"
    echo -e "${BCYAN}Select an option:${RESET}"
    echo -e "${WHITE}1) Start with default settings${RESET}"
    echo -e "${WHITE}2) Customize video information${RESET}"
    echo -e "${WHITE}3) Customize table of contents${RESET}"
    echo -e "${WHITE}4) Customize both video info and chapters${RESET}"
    echo -e "${WHITE}5) Exit${RESET}"
    echo -e "${WHITE}━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━━${RESET}"

    echo -n -e "${BGREEN}Enter choice [1-5]: ${RESET}"
    read -n 1 choice
    echo

    case $choice in
        1)
            echo -e "${BGREEN}Starting Matrix terminal...${RESET}"
            echo -e "${HIDE_CURSOR}"
            sleep 1
            main_animation
            ;;
        2)
            customize_video
            echo -e "${BGREEN}Starting Matrix terminal...${RESET}"
            sleep 1
            main_animation
            ;;
        3)
            customize_chapters
            echo -e "${BGREEN}Starting Matrix terminal...${RESET}"
            sleep 1
            main_animation
            ;;
        4)
            customize_video
            customize_chapters
            echo -e "${BGREEN}Starting Matrix terminal...${RESET}"
            sleep 1
            main_animation
            ;;
        5)
            cleanup
            ;;
        *)
            startup_menu
            ;;
    esac
}
