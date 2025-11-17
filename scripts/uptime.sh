#!/usr/bin/env bash

run_test() {
  local left="$1"
  local right="$2"
  echo "执行: diff <($left) <($right)"
  local diffout
  diffout=$(diff <($left) <($right) 2>&1 || true)
  if [[ -z "$diffout" ]]; then
    echo "结果: 通过"
  else
    echo "$diffout"
    echo "结果: 不通过"
  fi
  echo
}

run_test "uptime --help" "./target/debug/uptime-rs --help"
run_test "uptime" "./target/debug/uptime-rs"
# 已经在容器中验证过
run_test "uptime -c" "./target/debug/uptime-rs -c"
run_test "uptime -p" "./target/debug/uptime-rs -p"
run_test "uptime -r" "./target/debug/uptime-rs -r"
run_test "uptime -s" "./target/debug/uptime-rs -s"