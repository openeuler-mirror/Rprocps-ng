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

run_test "pwdx --help" "./target/debug/pwdx --help"
run_test "pwdx --version" "./target/debug/pwdx --version"
run_test "pwdx 1" "./target/debug/pwdx 1"
run_test "bash -lc 'pwdx 999999 2>&1'" "bash -lc './target/debug/pwdx 999999 2>&1'"
run_test "pwdx --help -h" "./target/debug/pwdx --help -h"
run_test "pwdx --version -V" "./target/debug/pwdx --version -V"
run_test "pwdx --xyz 2>&1" "./target/debug/pwdx --xyz 2>&1"
run_test "pwdx -x 2>&1" "./target/debug/pwdx -x 2>&1"
