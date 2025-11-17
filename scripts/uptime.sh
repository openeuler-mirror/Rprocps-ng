#!/usr/bin/env bash
# 同时需要在容器中测试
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
run_test "uptime -c" "./target/debug/uptime-rs -c"
run_test "uptime -p" "./target/debug/uptime-rs -p"
run_test "uptime -r" "./target/debug/uptime-rs -r"
run_test "uptime -s" "./target/debug/uptime-rs -s"
run_test "uptime --container" "./target/debug/uptime-rs --container"
run_test "uptime --pretty" "./target/debug/uptime-rs --pretty"
run_test "uptime --raw" "./target/debug/uptime-rs --raw"
run_test "uptime --since" "./target/debug/uptime-rs --since"
run_test "uptime -c -p" "./target/debug/uptime-rs -c -p"
run_test "uptime -c -r" "./target/debug/uptime-rs -c -r"
run_test "uptime -p -r" "./target/debug/uptime-rs -p -r"
run_test "uptime -c -s" "./target/debug/uptime-rs -c -s"
run_test "uptime -p -r -s" "./target/debug/uptime-rs -p -r -s"
run_test "uptime -c -p -r -s" "./target/debug/uptime-rs -c -p -r -s"
run_test "uptime -x" "./target/debug/uptime-rs -x"
run_test 'uptime ""' './target/debug/uptime-rs ""'