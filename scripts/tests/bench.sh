#!/usr/bin/env bash

TARGET_DIR="./target/release"

echo "=== Rprocps-ng vs 原生性能对比 ==="

echo -e "\n[1] 轻量级执行测试 (free)"
echo "Rprocps-ng:"
time $TARGET_DIR/free > /dev/null
echo "原生 procps-ng:"
time free > /dev/null

echo -e "\n[2] 高开销格式化与系统遍历测试 (top -b -n 1)"
echo "Rprocps-ng:"
time $TARGET_DIR/top -b -n 1 > /dev/null
echo "原生 procps-ng:"
time top -b -n 1 > /dev/null

echo -e "\n[3] 进程全量遍历测试 (ps aux)"
echo "Rprocps-ng:"
time $TARGET_DIR/ps aux > /dev/null
echo "原生 procps-ng:"
time ps aux > /dev/null
