#!/usr/bin/env bash

LEFT_BIN="pwdx"
RIGHT_BIN="./target/debug/pwdx"

if [[ ! -x "$RIGHT_BIN" ]]; then
  cargo build -p pwdx >/dev/null 2>&1 || cargo build -p pwdx
fi

CURRENT_PID="$$"
sleep 60 &
CHILD_PID="$!"
cleanup() { kill "$CHILD_PID" 2>/dev/null || true; wait "$CHILD_PID" 2>/dev/null || true; }
trap cleanup EXIT

cmd_out() {
  local cmd="$1"
  local out status
  out=$(bash -lc "env LC_ALL=C $cmd" 2>&1)
  status=$?
  printf "%s\n__EXIT:%d\n" "$out" "$status"
}

run_test() {
  local left="$1"
  local right="$2"
  echo "执行: diff <(cmd_out \"$left\") <(cmd_out \"$right\")"
  local diffout
  diffout=$(diff <(cmd_out "$left") <(cmd_out "$right") 2>&1 || true)
  if [[ -z "$diffout" ]]; then
    echo "结果: 通过"
  else
    echo "$diffout"
    echo "结果: 不通过"
  fi
  echo
}

run_test "$LEFT_BIN --help" "$RIGHT_BIN --help"
run_test "$LEFT_BIN --version" "$RIGHT_BIN --version"
run_test "$LEFT_BIN 1" "$RIGHT_BIN 1"
run_test "$LEFT_BIN $CURRENT_PID" "$RIGHT_BIN $CURRENT_PID"
run_test "$LEFT_BIN $CURRENT_PID $CHILD_PID 1" "$RIGHT_BIN $CURRENT_PID $CHILD_PID 1"

run_test "$LEFT_BIN 0" "$RIGHT_BIN 0"
run_test "$LEFT_BIN 2147483647" "$RIGHT_BIN 2147483647"
run_test "$LEFT_BIN 000$CURRENT_PID" "$RIGHT_BIN 000$CURRENT_PID"
run_test "$LEFT_BIN $CURRENT_PID $CURRENT_PID" "$RIGHT_BIN $CURRENT_PID $CURRENT_PID"

run_test "$LEFT_BIN" "$RIGHT_BIN"
run_test "$LEFT_BIN --xyz" "$RIGHT_BIN --xyz"
run_test "$LEFT_BIN -x" "$RIGHT_BIN -x"
run_test "$LEFT_BIN -1" "$RIGHT_BIN -1"
run_test "$LEFT_BIN abc" "$RIGHT_BIN abc"
run_test "$LEFT_BIN --help -h" "$RIGHT_BIN --help -h"
run_test "$LEFT_BIN --version -V" "$RIGHT_BIN --version -V"

run_test "echo $CURRENT_PID | xargs $LEFT_BIN" "echo $CURRENT_PID | xargs $RIGHT_BIN"
run_test "ps -o pid= -p $CURRENT_PID | xargs $LEFT_BIN" "ps -o pid= -p $CURRENT_PID | xargs $RIGHT_BIN"
run_test "ps -e -o pid= | head -n 3 | xargs -n1 $LEFT_BIN" "ps -e -o pid= | head -n 3 | xargs -n1 $RIGHT_BIN"
