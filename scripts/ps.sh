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

run_test "ps --help" "./target/debug/ps-rs --help"
run_test "ps" "./target/debug/ps-rs"
run_test "ps --help simple" "./target/debug/ps-rs --help simple"
run_test "ps --help list" "./target/debug/ps-rs --help list"
run_test "ps --help output" "./target/debug/ps-rs --help output"
run_test "ps --help threads" "./target/debug/ps-rs --help threads"
run_test "ps --help misc" "./target/debug/ps-rs --help misc"
run_test "ps --help all" "./target/debug/ps-rs --help all"
run_test "ps --help s" "./target/debug/ps-rs --help s"
run_test "ps --help l" "./target/debug/ps-rs --help l"
run_test "ps --help o" "./target/debug/ps-rs --help o"
run_test "ps --help t" "./target/debug/ps-rs --help t"
run_test "ps --help m" "./target/debug/ps-rs --help m"
run_test "ps --help a" "./target/debug/ps-rs --help a"