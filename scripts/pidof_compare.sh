#!/bin/bash
# pidof 对比测试脚本
# 比较 Rust 实现与系统原生 pidof 的行为

set -e

RUST_PIDOF="./target/debug/pidof"
SYSTEM_PIDOF="/usr/bin/pidof"

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
YELLOW='\033[1;33m'
NC='\033[0m' # No Color

# 测试计数器
TOTAL=0
PASSED=0
FAILED=0

# 检查系统 pidof 是否存在
if [ ! -x "$SYSTEM_PIDOF" ]; then
    echo -e "${YELLOW}警告: 系统未安装 pidof，跳过对比测试${NC}"
    exit 0
fi

# 检查 Rust pidof 是否存在
if [ ! -x "$RUST_PIDOF" ]; then
    echo "构建 pidof..."
    cargo build --package pidof
fi

echo "======================================"
echo "pidof 对比测试"
echo "======================================"
echo ""

# 测试函数
test_command() {
    local test_name="$1"
    local allow_dynamic="$2"  # 是否允许动态进程差异
    shift 2
    local args=("$@")
    
    TOTAL=$((TOTAL + 1))
    
    echo -n "测试 $TOTAL: $test_name ... "
    
    # 运行系统 pidof
    system_output=$($SYSTEM_PIDOF "${args[@]}" 2>&1 || true)
    system_exit=$?
    
    # 运行 Rust pidof
    rust_output=$($RUST_PIDOF "${args[@]}" 2>&1 || true)
    rust_exit=$?
    
    # 比较退出码
    if [ $system_exit -ne $rust_exit ]; then
        echo -e "${RED}失败${NC}"
        echo "  退出码不匹配: 系统=$system_exit, Rust=$rust_exit"
        FAILED=$((FAILED + 1))
        return
    fi
    
    # 比较输出（忽略空白差异）
    system_pids=$(echo "$system_output" | tr ' ' '\n' | sort -n | tr '\n' ' ' | xargs)
    rust_pids=$(echo "$rust_output" | tr ' ' '\n' | sort -n | tr '\n' ' ' | xargs)
    
    # 对于动态进程，只检查是否都找到了进程
    if [ "$allow_dynamic" = "yes" ]; then
        if [ -z "$system_pids" ] && [ -z "$rust_pids" ]; then
            echo -e "${GREEN}通过${NC}"
            PASSED=$((PASSED + 1))
            return
        elif [ -n "$system_pids" ] && [ -n "$rust_pids" ]; then
            echo -e "${GREEN}通过${NC} (动态进程)"
            PASSED=$((PASSED + 1))
            return
        fi
    fi
    
    # 严格比较 PID
    if [ "$system_pids" != "$rust_pids" ]; then
        echo -e "${RED}失败${NC}"
        echo "  输出不匹配:"
        echo "    系统: $system_pids"
        echo "    Rust: $rust_pids"
        FAILED=$((FAILED + 1))
        return
    fi
    
    echo -e "${GREEN}通过${NC}"
    PASSED=$((PASSED + 1))
}

# 测试用例
echo "基本功能测试:"
echo "---"

test_command "查找 systemd" "no" "systemd"
test_command "查找 init" "no" "init"
test_command "查找不存在的进程" "no" "nonexistent_xyz_12345"

echo ""
echo "选项测试:"
echo "---"

test_command "single-shot 模式" "no" "-s" "systemd"
test_command "自定义分隔符" "yes" "-S" "," "bash"
test_command "多个程序名" "no" "systemd" "init"

echo ""
echo "======================================"
echo "测试结果汇总"
echo "======================================"
echo "总计: $TOTAL"
echo -e "通过: ${GREEN}$PASSED${NC}"
echo -e "失败: ${RED}$FAILED${NC}"
echo ""

if [ $FAILED -eq 0 ]; then
    echo -e "${GREEN}所有测试通过！${NC}"
    exit 0
else
    echo -e "${RED}有 $FAILED 个测试失败${NC}"
    exit 1
fi