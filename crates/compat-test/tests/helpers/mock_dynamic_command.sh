#!/bin/bash
# Mock dynamic command for testing
# Usage: mock_dynamic_command.sh <iterations> <interval_ms> [options]

iterations=${1:-5}
interval_ms=${2:-100}
mode=${3:-simple}

# Convert milliseconds to seconds for sleep
interval_sec=$(echo "scale=3; $interval_ms / 1000" | bc)

case "$mode" in
    simple)
        # Simple mode: just print iteration number
        for i in $(seq 1 $iterations); do
            printf "\033[2J\033[H"  # Clear screen and move cursor to home
            echo "Iteration $i"
            echo "Timestamp: $(date +%s)"
            sleep $interval_sec
        done
        ;;
    
    ansi)
        # ANSI mode: use various ANSI sequences
        for i in $(seq 1 $iterations); do
            printf "\033[2J\033[H"  # Clear screen
            printf "\033[1;1H"      # Move cursor to home
            printf "\033[32mIteration $i\033[0m\n"  # Green text
            printf "\033[33mTimestamp: $(date +%s)\033[0m\n"  # Yellow text
            sleep $interval_sec
        done
        ;;
    
    partial)
        # Partial update mode: update specific lines
        printf "\033[2J\033[H"
        echo "Header Line"
        echo "Data Line 1: 0"
        echo "Data Line 2: 0"
        for i in $(seq 1 $iterations); do
            printf "\033[2;1H"  # Move to line 2
            printf "\033[KData Line 1: $i"  # Clear line and write
            printf "\033[3;1H"  # Move to line 3
            printf "\033[KData Line 2: $((i * 2))"  # Clear line and write
            sleep $interval_sec
        done
        ;;
    
    cursor)
        # Cursor movement mode: test various cursor movements
        for i in $(seq 1 $iterations); do
            printf "\033[2J\033[H"
            echo "Testing cursor movements"
            printf "\033[5;10H"  # Move to row 5, col 10
            echo "Position 1"
            printf "\033[10;20H"  # Move to row 10, col 20
            echo "Position 2"
            printf "\033[2A"  # Move up 2 lines
            echo " (moved up)"
            sleep $interval_sec
        done
        ;;
    
    *)
        echo "Unknown mode: $mode" >&2
        exit 1
        ;;
esac
