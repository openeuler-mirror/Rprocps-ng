#!/usr/bin/env bash
run_test() {
  local left="$1"
  local right="$2"
  local apply_filters=${PS_APPLY_FILTERS:-1}
  local left_cmd="$left"
  local right_cmd="$right"
  # 统一区域设置，避免本地化差异影响输出（如列名、日期格式等）
  left_cmd="env LC_ALL=C ${left_cmd}"
  right_cmd="env LC_ALL=C ${right_cmd}"
  if [[ "$apply_filters" -eq 1 ]]; then
    # 为动态对比增加稳定性：
    # - 排除自测进程本身：追加 "--deselect -C ps"（不影响 help 类用例）
    # 注意：只在命令不是 help 时追加，避免破坏帮助输出
    if [[ "$left_cmd" == ps* && "$left_cmd" != *"--help"* ]]; then
      left_cmd="$left_cmd --deselect -C ps"
    fi
    if [[ "$right_cmd" == ./target/debug/ps* && "$right_cmd" != *"--help"* ]]; then
      right_cmd="$right_cmd --deselect -C ps"
    fi
  fi
  echo "执行: diff <($left_cmd) <($right_cmd)"
  local diffout
  diffout=$(diff <($left_cmd) <($right_cmd) 2>&1 || true)
  if [[ -z "$diffout" ]]; then
    echo "结果: 通过"
  else
    echo "$diffout"
    echo "结果: 不通过"
  fi
  echo
}

# 结构化字段对比：仅比较稳定字段，减少时间/资源变化影响
# 使用固定列：pid,ppid,tty,comm，并按 pid 排序，去掉表头
run_struct() {
  local selection="$1" # 例如: "-A", "-e", "-a", "a r"
  local base_opts="--no-headers -eo pid,ppid,tty,comm --sort pid"
  local left_cmd="env LC_ALL=C ps ${selection} ${base_opts}"
  local right_cmd="env LC_ALL=C ./target/debug/ps ${selection} ${base_opts}"
  # 排除自测进程本身
  left_cmd+=" --deselect -C ps"
  right_cmd+=" --deselect -C ps"
  echo "执行(结构化): diff <(${left_cmd}) <(${right_cmd})"
  local diffout
  diffout=$(diff <(${left_cmd}) <(${right_cmd}) 2>&1 || true)
  if [[ -z "$diffout" ]]; then
    echo "结果: 通过"
  else
    echo "$diffout"
    echo "结果: 不通过"
  fi
  echo
}

# 基于同一 PID 集合进行结构化对比，避免采样窗口差异导致的集合不一致
# 从上游 ps 收集全集 PID，排除自身 ps，再对两侧以相同 PID 列表进行对比
run_struct_pidset_all() {
  local max=${PS_PIDSET_MAX:-200}
  # 收集所有 PID（去重排序）
  local all_pids
  all_pids=$(env LC_ALL=C ps -A -o pid --no-headers | awk '{print $1}' | sort -n | uniq)
  # 收集命令名为 ps 的 PID 以排除
  local ps_pids
  ps_pids=$(env LC_ALL=C ps -C ps -o pid --no-headers | awk '{print $1}')
  # 过滤掉 ps 的 PID
  local filtered
  if [[ -n "$ps_pids" ]]; then
    filtered=$(printf "%s\n" $all_pids | grep -vx -e $(printf "%s\n" $ps_pids | paste -sd ' -e ' -))
  else
    filtered=$all_pids
  fi
  # 限制数量以避免命令行过长
  local limited
  limited=$(printf "%s\n" $filtered | head -n "$max")
  if [[ -z "$limited" ]]; then
    echo "PID 集为空，跳过"
    return 0
  fi
  # 组装逗号分隔的 PID 列表供 -p 使用
  local pidlist
  pidlist=$(printf "%s," $limited | sed 's/,$//')
  local cols="--no-headers -o pid,ppid,tty,comm --sort pid"
  local left_cmd="env LC_ALL=C ps -p ${pidlist} ${cols}"
  local right_cmd="env LC_ALL=C ./target/debug/ps -p ${pidlist} ${cols}"
  echo "执行(结构化:PID集): diff <(${left_cmd}) <(${right_cmd})"
  local diffout
  diffout=$(diff <(${left_cmd}) <(${right_cmd}) 2>&1 || true)
  if [[ -z "$diffout" ]]; then
    echo "结果: 通过"
  else
    echo "$diffout"
    echo "结果: 不通过"
  fi
  echo
}

group_basic() {
  run_test "ps" "./target/debug/ps"
}

group_help() {
  run_test "ps --help" "./target/debug/ps --help"
  run_test "ps --help simple" "./target/debug/ps --help simple"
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
}

group_selection() {
  run_test "ps -A" "./target/debug/ps -A"
  run_test "ps -e" "./target/debug/ps -e"
  run_test "ps -a" "./target/debug/ps -a"
  run_test "ps a" "./target/debug/ps a"
  run_test "ps -d" "./target/debug/ps -d"
  run_test "ps -N" "./target/debug/ps -N"
  run_test "ps --deselect" "./target/debug/ps --deselect"
  run_test "ps r" "./target/debug/ps r"
  run_test "ps -A r" "./target/debug/ps -A r"
  run_test "ps rT" "./target/debug/ps rT"
  run_test "ps T" "./target/debug/ps T"
  run_test "ps T a" "./target/debug/ps T a"
  run_test "ps -A T" "./target/debug/ps -A T"
  run_test "ps x" "./target/debug/ps x"
  run_test "ps ax" "./target/debug/ps ax"
  run_test "ps -e x" "./target/debug/ps -e x"
  run_test "ps -a r" "./target/debug/ps -a r"
  run_test "ps -a x" "./target/debug/ps -a x"
  run_test "ps a r" "./target/debug/ps a r"
  run_test "ps a x" "./target/debug/ps a x"
  run_test "ps -d r" "./target/debug/ps -d r"
  run_test "ps -N r" "./target/debug/ps -N r"
  run_test "ps -N T" "./target/debug/ps -N T"
  run_test "ps -N x" "./target/debug/ps -N x"
  run_test "ps a T" "./target/debug/ps a T"
  run_test "ps x r" "./target/debug/ps x r"
  run_test "ps -A r T" "./target/debug/ps -A r T"
  run_test "ps -e x r" "./target/debug/ps -e x r"
  run_test "ps a r T" "./target/debug/ps a r T"
  run_test "ps -N r T" "./target/debug/ps -N r T"
  run_test "ps -N x r" "./target/debug/ps -N x r"
  run_test "ps -N x T" "./target/debug/ps -N x T"
  run_test "ps a -N r" "./target/debug/ps a -N r"
  run_test "ps T r" "./target/debug/ps T r"
  run_test "ps -e T" "./target/debug/ps -e T"
  run_test "ps -A x" "./target/debug/ps -A x"
  run_test "ps -N a" "./target/debug/ps -N a"
  run_test "ps -N d" "./target/debug/ps -N d"
  run_test "ps -d T" "./target/debug/ps -d T"
  run_test "ps x T" "./target/debug/ps x T"
  run_test "ps -N -A" "./target/debug/ps -N -A"
  run_test "ps -N -e" "./target/debug/ps -N -e"
  run_test "ps -a T" "./target/debug/ps -a T"
  run_test "ps -d x r" "./target/debug/ps -d x r"
  run_test "ps -N a x" "./target/debug/ps -N a x"
}

# 结构化选择对比（稳定字段）：避免非确定性列影响
group_struct_selection() {
  run_struct "-A"
  run_struct "-e"
  run_struct "-a"
  run_struct "a"
  run_struct "-d"
  run_struct "-N"
  run_struct "x"
  run_struct "ax"
  run_struct "-e x"
}

# 使用同一 PID 集进行结构化对比，进一步提升稳定性
group_struct_pidset() {
  run_struct_pidset_all
}

group_c() {
  run_test "ps c" "./target/debug/ps c"
  run_test "ps c a" "./target/debug/ps c a"
  run_test "ps c l -c" "./target/debug/ps c l -c"
}

group_e() {
  run_test "ps e" "./target/debug/ps e"
  run_test "ps e a" "./target/debug/ps e a"
  run_test "ps e l -c" "./target/debug/ps e l -c"
}

group_C() {
  run_test "ps -C bash" "./target/debug/ps -C bash"
  run_test "ps -C bash,sshd" "./target/debug/ps -C bash,sshd"
  run_test "ps -C bash sshd" "./target/debug/ps -C bash sshd"
}

group_G() {
  run_test "ps -G root" "./target/debug/ps -G root"
  run_test "ps -G 0" "./target/debug/ps -G 0"
  run_test "ps -G root,sshd" "./target/debug/ps -G root,sshd"
  run_test "ps -G root sshd" "./target/debug/ps -G root sshd"
}

group_g() {
  run_test "ps -g root" "./target/debug/ps -g root"
  run_test "ps -g 1" "./target/debug/ps -g 1"
  run_test "ps -g root,0" "./target/debug/ps -g root,0"
  run_test "ps -g root sshd" "./target/debug/ps -g root sshd"
}

group_p() {
  run_test "ps -p 1" "./target/debug/ps -p 1"
  run_test "ps -p 1 2" "./target/debug/ps -p 1 2"
  run_test "ps -p 1,2" "./target/debug/ps -p 1,2"
  run_test "ps p 1" "./target/debug/ps p 1"
  run_test "ps p 1 2" "./target/debug/ps p 1 2"
  run_test "ps p 1,2" "./target/debug/ps p 1,2"
}

group_ppid() {
  run_test "ps --ppid 1" "./target/debug/ps --ppid 1"
  run_test "ps --ppid 1 2" "./target/debug/ps --ppid 1 2"
  run_test "ps --ppid 1,2" "./target/debug/ps --ppid 1,2"
}

group_q() {
  run_test "ps -q 1" "./target/debug/ps -q 1"
  run_test "ps -q 1 2" "./target/debug/ps -q 1 2"
  run_test "ps -q 1,2" "./target/debug/ps -q 1,2"
  run_test "ps q 1" "./target/debug/ps q 1"
  run_test "ps q 1 2" "./target/debug/ps q 1 2"
  run_test "ps q 1,2" "./target/debug/ps q 1,2"
}

group_sid() {
  run_test "ps -s 1" "./target/debug/ps -s 1"
  run_test "ps -s 1 2" "./target/debug/ps -s 1 2"
  run_test "ps --sid 1,2" "./target/debug/ps --sid 1,2"
  run_test "ps --sid 1 2" "./target/debug/ps --sid 1 2"
}

group_tty() {
  run_test "ps -t ?" "./target/debug/ps -t ?"
  run_test "ps -t pts/0" "./target/debug/ps -t pts/0"
  run_test "ps -t pts/0 pts/1" "./target/debug/ps -t pts/0 pts/1"
  run_test "ps --tty pts/0,pts/1" "./target/debug/ps --tty pts/0,pts/1"
  run_test "ps t pts/0" "./target/debug/ps t pts/0"
}

group_H() {
  run_test "ps H" "./target/debug/ps H"
  run_test "ps -A H" "./target/debug/ps -A H"
}

group_L_lwp() {
  run_test "ps -L" "./target/debug/ps -L"
  run_test "ps -A -L" "./target/debug/ps -A -L"
}

group_m() {
  run_test "ps -m" "./target/debug/ps -m"
  run_test "ps m" "./target/debug/ps m"
  run_test "ps -A -m" "./target/debug/ps -A -m"
}

group_T_spid() {
  run_test "ps -T" "./target/debug/ps -T"
  run_test "ps -A -T" "./target/debug/ps -A -T"
}

group_lc_sched() {
  run_test "ps -l" "./target/debug/ps -l"
  run_test "ps -l -c" "./target/debug/ps -l -c"
  run_test "ps -c -l" "./target/debug/ps -c -l"
  run_test "ps l -c" "./target/debug/ps l -c"
}

group_user_effective() {
  run_test "ps -u root" "./target/debug/ps -u root"
  run_test "ps -u 0" "./target/debug/ps -u 0"
  run_test "ps -u root,sshd" "./target/debug/ps -u root,sshd"
  run_test "ps -u root sshd" "./target/debug/ps -u root sshd"
  run_test "ps U root" "./target/debug/ps U root"
  run_test "ps U root,sshd" "./target/debug/ps U root,sshd"
}

group_user_real() {
  run_test "ps -U root" "./target/debug/ps -U root"
  run_test "ps -U 0" "./target/debug/ps -U 0"
  run_test "ps -U root,sshd" "./target/debug/ps -U root,sshd"
  run_test "ps -U root sshd" "./target/debug/ps -U root sshd"
  run_test "ps --User root" "./target/debug/ps --User root"
  run_test "ps --User root,sshd" "./target/debug/ps --User root,sshd"
}

group_sort() {
  run_test "ps --sort pid" "./target/debug/ps --sort pid"
  run_test "ps --sort -pid" "./target/debug/ps --sort -pid"
  run_test "ps --sort rss" "./target/debug/ps --sort rss"
  run_test "ps --sort -rss" "./target/debug/ps --sort -rss"
  run_test "ps k pid" "./target/debug/ps k pid"
  run_test "ps kpid,-rss" "./target/debug/ps kpid,-rss"
  run_test "ps k pid,-rss" "./target/debug/ps k pid,-rss"
}

group_format_spec() {
  run_test "ps L" "./target/debug/ps L"
}

group_numeric() {
  run_test "ps n" "./target/debug/ps n"
  run_test "ps -l n" "./target/debug/ps -l n"
  run_test "ps l n" "./target/debug/ps l n"
}

group_cumulative() {
  run_test "ps S" "./target/debug/ps S"
  run_test "ps --cumulative" "./target/debug/ps --cumulative"
  run_test "ps -l S" "./target/debug/ps -l S"
  run_test "ps l S" "./target/debug/ps l S"
}

run_all() {
  group_basic
  group_help
  group_selection
  group_struct_selection
  group_struct_pidset
  group_c
  group_e
  group_C
  group_G
  group_g
  group_p
  group_ppid
  group_q
  group_sid
  group_tty
  group_H
  group_L_lwp
  group_m
  group_T_spid
  group_lc_sched
  group_user_effective
  group_user_real
  group_sort
  group_format_spec
  group_numeric
  group_cumulative
}

if [[ $# -eq 0 ]]; then
  run_all
else
  for name in "$@"; do
    case "$name" in
      all) run_all ;;
      basic) group_basic ;;
      help) group_help ;;
      selection) group_selection ;;
      c) group_c ;;
      e) group_e ;;
      C) group_C ;;
      G) group_G ;;
      g) group_g ;;
      p) group_p ;;
      ppid) group_ppid ;;
      q) group_q ;;
      sid) group_sid ;;
      tty) group_tty ;;
      H) group_H ;;
      L) group_L_lwp ;;
      m) group_m ;;
      T) group_T_spid ;;
      lc) group_lc_sched ;;
      user) group_user_effective ;;
      User) group_user_real ;;
      sort) group_sort ;;
      format) group_format_spec ;;
      numeric) group_numeric ;;
      cumulative) group_cumulative ;;
      struct_selection) group_struct_selection ;;
      struct_pidset) group_struct_pidset ;;
      *) echo "unknown group: $name" ;;
    esac
  done
fi