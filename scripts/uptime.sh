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

run_test "uptime --help" "./target/debug/uptime --help"
run_test "uptime" "./target/debug/uptime"
run_test "uptime -c" "./target/debug/uptime -c"
run_test "uptime -p" "./target/debug/uptime -p"
run_test "uptime -r" "./target/debug/uptime -r"
run_test "uptime -s" "./target/debug/uptime -s"
run_test "uptime --container" "./target/debug/uptime --container"
run_test "uptime --pretty" "./target/debug/uptime --pretty"
run_test "uptime --raw" "./target/debug/uptime --raw"
run_test "uptime --since" "./target/debug/uptime --since"
run_test "uptime -c -p" "./target/debug/uptime -c -p"
run_test "uptime -c -r" "./target/debug/uptime -c -r"
run_test "uptime -p -r" "./target/debug/uptime -p -r"
run_test "uptime -c -s" "./target/debug/uptime -c -s"
run_test "uptime -p -r -s" "./target/debug/uptime -p -r -s"
run_test "uptime -c -p -r -s" "./target/debug/uptime -c -p -r -s"
run_test "uptime -x" "./target/debug/uptime -x"
run_test 'uptime ""' './target/debug/uptime ""'