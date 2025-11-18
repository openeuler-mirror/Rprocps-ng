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

run_test "ps --help" "./target/debug/ps --help"
run_test "ps" "./target/debug/ps"
run_test "ps -A" "./target/debug/ps -A"
run_test "ps -e" "./target/debug/ps -e"
run_test "ps -a" "./target/debug/ps -a"
run_test "ps a" "./target/debug/ps a"
run_test "ps -d" "./target/debug/ps -d"
run_test "ps -N" "./target/debug/ps -N"
run_test "ps --deselect" "./target/debug/ps --deselect"
run_test "ps --help simple" "./target/debug/ps --help simple"
run_test "ps r" "./target/debug/ps r"
run_test "ps -A r" "./target/debug/ps -A r"
run_test "ps rT" "./target/debug/ps rT"
run_test "ps T" "./target/debug/ps T"
run_test "ps T a" "./target/debug/ps T a"
run_test "ps -A T" "./target/debug/ps -A T"
run_test "ps x" "./target/debug/ps x"
run_test "ps ax" "./target/debug/ps ax"
run_test "ps -e x" "./target/debug/ps -e x"
run_test "ps --help list" "./target/debug/ps --help list"
run_test "ps --help output" "./target/debug/ps --help output"
run_test "ps --help threads" "./target/debug/ps --help threads"
run_test "ps --help misc" "./target/debug/ps --help misc"
run_test "ps --help all" "./target/debug/ps --help all"
run_test "ps --help s" "./target/debug/ps --help s"
run_test "ps --help l" "./target/debug/ps --help l"
run_test "ps --help o" "./target/debug/ps --help o"
run_test "ps --help t" "./target/debug/ps --help t"
run_test "ps --help m" "./target/debug/ps --help m"
run_test "ps --help a" "./target/debug/ps --help a"