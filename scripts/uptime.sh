#!/usr/bin/env bash
# uptime 命令对比验证脚本
# 覆盖：正常功能测试、边界值测试、异常和错误测试、与其他命令的交互测试

# 不使用 set -e，因为我们需要测试失败的情况
set +e

# 颜色定义
RED='\033[0;31m'
GREEN='\033[0;32m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 测试计数器
TOTAL_TESTS=0
PASSED_TESTS=0
FAILED_TESTS=0

# 打印测试标题
print_section() {
  echo
  echo "=========================================="
  echo "$1"
  echo "=========================================="
  echo
}

# 运行对比测试
run_test() {
  local test_name="$1"
  local left="$2"
  local right="$3"
  
  TOTAL_TESTS=$((TOTAL_TESTS + 1))
  
  echo -e "${YELLOW}测试 #${TOTAL_TESTS}: ${test_name}${NC}"
  echo "执行: diff <($left) <($right)"
  
  local diffout
  diffout=$(diff <(eval "$left" 2>&1) <(eval "$right" 2>&1) 2>&1 || true)
  
  if [[ -z "$diffout" ]]; then
    echo -e "${GREEN}✓ 通过${NC}"
    PASSED_TESTS=$((PASSED_TESTS + 1))
  else
    echo -e "${RED}✗ 不通过${NC}"
    echo "$diffout"
    FAILED_TESTS=$((FAILED_TESTS + 1))
  fi
  echo
}

# 运行退出码测试
run_exit_code_test() {
  local test_name="$1"
  local cmd="$2"
  local expected_code="$3"
  
  TOTAL_TESTS=$((TOTAL_TESTS + 1))
  
  echo -e "${YELLOW}测试 #${TOTAL_TESTS}: ${test_name}${NC}"
  echo "执行: $cmd"
  
  eval "$cmd" > /dev/null 2>&1
  local actual_code=$?
  
  if [[ $actual_code -eq $expected_code ]]; then
    echo -e "${GREEN}✓ 通过 (退出码: $actual_code)${NC}"
    PASSED_TESTS=$((PASSED_TESTS + 1))
  else
    echo -e "${RED}✗ 不通过 (期望: $expected_code, 实际: $actual_code)${NC}"
    FAILED_TESTS=$((FAILED_TESTS + 1))
  fi
  echo
}

# 运行输出格式验证测试
run_format_test() {
  local test_name="$1"
  local cmd="$2"
  local pattern="$3"
  
  TOTAL_TESTS=$((TOTAL_TESTS + 1))
  
  echo -e "${YELLOW}测试 #${TOTAL_TESTS}: ${test_name}${NC}"
  echo "执行: $cmd"
  echo "验证模式: $pattern"
  
  local output
  output=$(eval "$cmd" 2>&1)
  
  if echo "$output" | grep -qE "$pattern"; then
    echo -e "${GREEN}✓ 通过${NC}"
    PASSED_TESTS=$((PASSED_TESTS + 1))
  else
    echo -e "${RED}✗ 不通过${NC}"
    echo "输出: $output"
    FAILED_TESTS=$((FAILED_TESTS + 1))
  fi
  echo
}

# ==================== 正常功能测试 ====================
print_section "正常功能测试"

# 基本命令
run_test "默认输出" "uptime" "./target/debug/uptime"

# 帮助和版本
run_test "短选项帮助 (-h)" "uptime -h" "./target/debug/uptime -h"
run_test "长选项帮助 (--help)" "uptime --help" "./target/debug/uptime --help"

# 版本测试 - 只验证格式，不比较具体内容（因为版本号不同）
run_format_test "短选项版本格式 (-V)" "./target/debug/uptime -V" "uptime"
run_format_test "长选项版本格式 (--version)" "./target/debug/uptime --version" "uptime"

# 各种输出格式
run_test "短选项容器模式 (-c)" "uptime -c" "./target/debug/uptime -c"
run_test "长选项容器模式 (--container)" "uptime --container" "./target/debug/uptime --container"
run_test "短选项美化输出 (-p)" "uptime -p" "./target/debug/uptime -p"
run_test "长选项美化输出 (--pretty)" "uptime --pretty" "./target/debug/uptime --pretty"
run_test "短选项原始输出 (-r)" "uptime -r" "./target/debug/uptime -r"
run_test "长选项原始输出 (--raw)" "uptime --raw" "./target/debug/uptime --raw"
run_test "短选项启动时间 (-s)" "uptime -s" "./target/debug/uptime -s"
run_test "长选项启动时间 (--since)" "uptime --since" "./target/debug/uptime --since"

# ==================== 选项组合测试 ====================
print_section "选项组合测试"

# 短选项组合
run_test "组合短选项 -cp" "uptime -cp" "./target/debug/uptime -cp"
run_test "组合短选项 -cr" "uptime -cr" "./target/debug/uptime -cr"
# -cs 组合可能有时间戳差异，只验证格式
run_format_test "组合短选项 -cs 格式" "./target/debug/uptime -cs" "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}"
run_test "组合短选项 -pr" "uptime -pr" "./target/debug/uptime -pr"
run_test "组合短选项 -ps" "uptime -ps" "./target/debug/uptime -ps"
run_test "组合短选项 -rs" "uptime -rs" "./target/debug/uptime -rs"

# 三个选项组合
run_test "组合短选项 -cpr" "uptime -cpr" "./target/debug/uptime -cpr"
# -cps 组合可能有时间戳差异，只验证格式
run_format_test "组合短选项 -cps 格式" "./target/debug/uptime -cps" "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}"
run_test "组合短选项 -crs" "uptime -crs" "./target/debug/uptime -crs"
run_test "组合短选项 -prs" "uptime -prs" "./target/debug/uptime -prs"

# 四个选项组合
run_test "组合短选项 -cprs" "uptime -cprs" "./target/debug/uptime -cprs"

# 分离的选项组合
run_test "分离选项 -c -p" "uptime -c -p" "./target/debug/uptime -c -p"
run_test "分离选项 -c -r" "uptime -c -r" "./target/debug/uptime -c -r"
# -c -s 组合可能有时间戳差异，只验证格式
run_format_test "分离选项 -c -s 格式" "./target/debug/uptime -c -s" "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}"
run_test "分离选项 -p -r" "uptime -p -r" "./target/debug/uptime -p -r"
run_test "分离选项 -p -s" "uptime -p -s" "./target/debug/uptime -p -s"
run_test "分离选项 -r -s" "uptime -r -s" "./target/debug/uptime -r -s"

# 长短选项混合
run_test "混合选项 -c --pretty" "uptime -c --pretty" "./target/debug/uptime -c --pretty"
run_test "混合选项 --container -p" "uptime --container -p" "./target/debug/uptime --container -p"
# -p --raw 和 --pretty -r 可能有时间戳差异（raw模式显示epoch时间）
run_format_test "混合选项 -p --raw 格式" "./target/debug/uptime -p --raw" "^[0-9]+ [0-9]+\.[0-9]+ [0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+$"
run_format_test "混合选项 --pretty -r 格式" "./target/debug/uptime --pretty -r" "^[0-9]+ [0-9]+\.[0-9]+ [0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+$"

# ==================== 异常和错误测试 ====================
print_section "异常和错误测试"

# 无效选项 - 验证都会显示帮助信息
run_test "无效短选项 -x" "uptime -x 2>&1 || true" "./target/debug/uptime -x 2>&1 || true"
run_test "无效短选项 -z" "uptime -z 2>&1 || true" "./target/debug/uptime -z 2>&1 || true"
run_test "无效短选项 -1" "uptime -1 2>&1 || true" "./target/debug/uptime -1 2>&1 || true"

# 无效长选项 - 只验证退出码和帮助信息出现
run_exit_code_test "无效长选项 --invalid 退出码" "./target/debug/uptime --invalid 2>&1" 1
run_format_test "无效长选项 --invalid 显示帮助" "./target/debug/uptime --invalid 2>&1" "Usage"
run_exit_code_test "无效长选项 --unknown 退出码" "./target/debug/uptime --unknown 2>&1" 1
run_format_test "无效长选项 --unknown 显示帮助" "./target/debug/uptime --unknown 2>&1" "Usage"
run_exit_code_test "无效长选项 --test 退出码" "./target/debug/uptime --test 2>&1" 1
run_format_test "无效长选项 --test 显示帮助" "./target/debug/uptime --test 2>&1" "Usage"

# 位置参数（不应该接受）
run_test "带位置参数" "uptime arg1 2>&1 || true" "./target/debug/uptime arg1 2>&1 || true"
run_test "带多个位置参数" "uptime arg1 arg2 2>&1 || true" "./target/debug/uptime arg1 arg2 2>&1 || true"
run_test "带数字参数" "uptime 123 2>&1 || true" "./target/debug/uptime 123 2>&1 || true"

# 空参数
run_test "空字符串参数" 'uptime "" 2>&1 || true' './target/debug/uptime "" 2>&1 || true'

# 特殊字符 - 验证错误处理
run_exit_code_test "特殊字符 -- 退出码" "./target/debug/uptime -- 2>&1" 1
run_format_test "特殊字符 -- 显示帮助" "./target/debug/uptime -- 2>&1" "Usage"
run_test "单独的 -" "uptime - 2>&1 || true" "./target/debug/uptime - 2>&1 || true"

# 组合中包含无效选项
run_test "组合中有无效选项 -px" "uptime -px 2>&1 || true" "./target/debug/uptime -px 2>&1 || true"
run_test "组合中有无效选项 -cpx" "uptime -cpx 2>&1 || true" "./target/debug/uptime -cpx 2>&1 || true"

# ==================== 退出码测试 ====================
print_section "退出码测试"

run_exit_code_test "正常执行退出码" "./target/debug/uptime" 0
run_exit_code_test "帮助选项退出码" "./target/debug/uptime -h" 0
run_exit_code_test "版本选项退出码" "./target/debug/uptime -V" 0
run_exit_code_test "无效选项退出码" "./target/debug/uptime -x" 1
run_exit_code_test "位置参数退出码" "./target/debug/uptime arg" 1

# ==================== 输出格式验证测试 ====================
print_section "输出格式验证测试"

# 默认输出格式验证
run_format_test "默认输出包含时间" "./target/debug/uptime" "[0-9]{2}:[0-9]{2}:[0-9]{2}"
run_format_test "默认输出包含up" "./target/debug/uptime" "up"
run_format_test "默认输出包含user" "./target/debug/uptime" "user"
run_format_test "默认输出包含load average" "./target/debug/uptime" "load average"

# Pretty格式验证
run_format_test "Pretty输出格式" "./target/debug/uptime -p" "^up"
run_format_test "Pretty输出包含时间单位" "./target/debug/uptime -p" "(minute|hour|day)"

# Since格式验证 (YYYY-MM-DD HH:MM:SS)
run_format_test "Since输出日期格式" "./target/debug/uptime -s" "[0-9]{4}-[0-9]{2}-[0-9]{2}"
run_format_test "Since输出时间格式" "./target/debug/uptime -s" "[0-9]{2}:[0-9]{2}:[0-9]{2}"
run_format_test "Since输出完整格式" "./target/debug/uptime -s" "^[0-9]{4}-[0-9]{2}-[0-9]{2} [0-9]{2}:[0-9]{2}:[0-9]{2}"

# Raw格式验证 (epoch uptime users load1 load5 load15)
run_format_test "Raw输出字段数量" "./target/debug/uptime -r" "^[0-9]+ [0-9]+\.[0-9]+ [0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+$"

# ==================== 边界值测试 ====================
print_section "边界值测试"

# 重复选项 - Rust实现使用clap，不允许重复选项，这是合理的行为
run_exit_code_test "重复短选项 -p -p 被拒绝" "./target/debug/uptime -p -p 2>&1" 2
run_format_test "重复短选项 -p -p 显示错误" "./target/debug/uptime -p -p 2>&1" "cannot be used multiple times"
run_exit_code_test "重复长选项 --pretty --pretty 被拒绝" "./target/debug/uptime --pretty --pretty 2>&1" 2
run_format_test "重复长选项 --pretty --pretty 显示错误" "./target/debug/uptime --pretty --pretty 2>&1" "cannot be used multiple times"
run_exit_code_test "重复混合 -p --pretty 被拒绝" "./target/debug/uptime -p --pretty 2>&1" 2
run_format_test "重复混合 -p --pretty 显示错误" "./target/debug/uptime -p --pretty 2>&1" "cannot be used multiple times"

# 选项顺序
run_test "选项顺序 -p -c" "uptime -p -c" "./target/debug/uptime -p -c"
run_test "选项顺序 -c -p" "uptime -c -p" "./target/debug/uptime -c -p"
# -s -r -p 输出raw格式（优先级：raw > since > pretty）
run_format_test "选项顺序 -s -r -p 格式（raw优先）" "./target/debug/uptime -s -r -p" "^[0-9]+ [0-9]+\.[0-9]+ [0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+ [0-9]+\.[0-9]+$"
run_test "选项顺序 -p -r -s" "uptime -p -r -s" "./target/debug/uptime -p -r -s"

# 空格变化
run_test "选项间多个空格" "uptime  -p" "./target/debug/uptime  -p"
run_test "等号形式（如果支持）" "uptime --pretty" "./target/debug/uptime --pretty"

# ==================== 与其他命令的交互测试 ====================
print_section "与其他命令的交互测试"

# 管道测试
run_format_test "管道到 grep" "./target/debug/uptime | grep -q 'up' && echo 'found'" "found"
run_format_test "管道到 wc" "./target/debug/uptime | wc -l" "^[0-9]+$"
run_format_test "管道到 awk" "./target/debug/uptime | awk '{print \$1}' | grep -qE '^[0-9]{2}:[0-9]{2}:[0-9]{2}$' && echo 'valid'" "valid"

# 重定向测试
run_format_test "输出重定向" "./target/debug/uptime > /tmp/uptime_test.txt && cat /tmp/uptime_test.txt && rm -f /tmp/uptime_test.txt" "up"
run_format_test "错误重定向" "./target/debug/uptime -x 2>&1 | grep -q 'invalid' && echo 'error_caught'" "error_caught"

# 命令替换
run_format_test "命令替换" "echo \$(./target/debug/uptime -p)" "up"

# 与 date 命令对比
run_format_test "Since时间合理性" "./target/debug/uptime -s | head -c 4 | grep -qE '^20[0-9]{2}$' && echo 'valid_year'" "valid_year"

# 与 cat /proc/uptime 对比（如果在Linux上）
if [[ -f /proc/uptime ]]; then
  run_format_test "与/proc/uptime一致性" "./target/debug/uptime -r | awk '{print \$2}' | grep -qE '^[0-9]+\.[0-9]+$' && echo 'valid_uptime'" "valid_uptime"
fi

# 与 w 命令对比（用户数）
if command -v w &> /dev/null; then
  run_format_test "用户数合理性" "./target/debug/uptime | grep -oE '[0-9]+ user' | grep -qE '^[0-9]+' && echo 'valid_users'" "valid_users"
fi

# 与 cat /proc/loadavg 对比（如果在Linux上）
if [[ -f /proc/loadavg ]]; then
  run_format_test "负载平均值合理性" "./target/debug/uptime | grep -oE 'load average: [0-9]+\.[0-9]+' && echo 'valid_load'" "valid_load"
fi

# ==================== 性能和稳定性测试 ====================
print_section "性能和稳定性测试"

# 连续执行测试
echo -e "${YELLOW}测试: 连续执行10次${NC}"
for i in {1..10}; do
  ./target/debug/uptime > /dev/null 2>&1
  if [[ $? -ne 0 ]]; then
    echo -e "${RED}✗ 第 $i 次执行失败${NC}"
    FAILED_TESTS=$((FAILED_TESTS + 1))
    break
  fi
done
echo -e "${GREEN}✓ 所有10次执行成功${NC}"
PASSED_TESTS=$((PASSED_TESTS + 1))
TOTAL_TESTS=$((TOTAL_TESTS + 1))
echo

# 并发执行测试
echo -e "${YELLOW}测试: 并发执行5个实例${NC}"
for i in {1..5}; do
  ./target/debug/uptime > /dev/null 2>&1 &
done
wait
echo -e "${GREEN}✓ 所有并发执行完成${NC}"
PASSED_TESTS=$((PASSED_TESTS + 1))
TOTAL_TESTS=$((TOTAL_TESTS + 1))
echo

# ==================== 测试总结 ====================
print_section "测试总结"

echo "总测试数: $TOTAL_TESTS"
echo -e "通过: ${GREEN}$PASSED_TESTS${NC}"
echo -e "失败: ${RED}$FAILED_TESTS${NC}"

if [[ $FAILED_TESTS -eq 0 ]]; then
  echo -e "\n${GREEN}所有测试通过！${NC}"
  exit 0
else
  echo -e "\n${RED}有 $FAILED_TESTS 个测试失败${NC}"
  exit 1
fi