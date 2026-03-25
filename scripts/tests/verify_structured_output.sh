#!/bin/bash
# 验证ps工具结构化输出功能的脚本

set -e

echo "=== PS工具结构化输出功能验证 ==="
echo

# 颜色定义
GREEN='\033[0;32m'
RED='\033[0;31m'
NC='\033[0m' # No Color

# 测试计数器
PASSED=0
FAILED=0

# 测试函数
test_case() {
    local name="$1"
    local command="$2"
    local expected_exit_code="${3:-0}"
    
    echo -n "测试: $name ... "
    
    if eval "$command" > /dev/null 2>&1; then
        actual_exit_code=0
    else
        actual_exit_code=$?
    fi
    
    if [ "$actual_exit_code" -eq "$expected_exit_code" ]; then
        echo -e "${GREEN}✓ PASSED${NC}"
        ((PASSED++))
        return 0
    else
        echo -e "${RED}✗ FAILED${NC} (expected exit code $expected_exit_code, got $actual_exit_code)"
        ((FAILED++))
        return 1
    fi
}

# 确保ps已编译
if [ ! -f "./target/debug/ps" ]; then
    echo "编译ps工具..."
    cargo build -p ps
    echo
fi

PS="./target/debug/ps"

echo "--- 基本功能测试 ---"
echo

# 测试1: 默认文本模式
test_case "默认文本模式" "$PS -p 1"

# 测试2: JSON输出
test_case "JSON输出" "$PS --json -p 1 | python3 -m json.tool"

# 测试3: YAML输出
test_case "YAML输出" "$PS --yaml -p 1 | python3 -c 'import sys, yaml; yaml.safe_load(sys.stdin)'"

# 测试4: Pretty JSON
test_case "Pretty JSON输出" "$PS --json --pretty -p 1 | python3 -m json.tool"

# 测试5: Schema版本
test_case "Schema版本查询" "$PS --schema-version | python3 -m json.tool"

echo
echo "--- 参数约束测试 ---"
echo

# 测试6: JSON和YAML冲突
test_case "JSON和YAML冲突检测" "$PS --json --yaml -p 1" 2

# 测试7: Pretty需要JSON
test_case "Pretty需要JSON检测" "$PS --pretty -p 1" 2

echo
echo "--- 输出结构验证 ---"
echo

# 测试8: JSON顶层结构
test_case "JSON顶层结构" "$PS --json -p 1 | python3 -c \"
import sys, json
data = json.load(sys.stdin)
assert 'schema' in data
assert 'timestamp' in data
assert 'metadata' in data
assert 'data' in data
assert data['schema']['name'] == 'process_list'
assert data['schema']['version'] == '1.0.0'
\""

# 测试9: 元数据完整性
test_case "元数据完整性" "$PS --json -p 1 | python3 -c \"
import sys, json
data = json.load(sys.stdin)
m = data['metadata']
assert 'hostname' in m
assert 'kernel_version' in m
assert 'architecture' in m
assert 'collection_metadata' in m
assert 'command_args' in m['collection_metadata']
assert 'collection_duration_ms' in m['collection_metadata']
\""

# 测试10: 进程字段命名
test_case "字段命名规范(snake_case)" "$PS --json -p 1 | python3 -c \"
import sys, json
data = json.load(sys.stdin)
p = data['data']['processes'][0]
assert 'vsize_bytes' in p
assert 'rss_bytes' in p
assert 'cpu_ticks' in p
assert 'utime_ticks' in p
assert 'stime_ticks' in p
assert 'start_time' in p
# 验证不使用camelCase
assert 'vsizeBytes' not in p
assert 'rssBytes' not in p
\""

# 测试11: 状态标准化
test_case "进程状态标准化" "$PS --json -e | python3 -c \"
import sys, json
data = json.load(sys.stdin)
processes = data['data']['processes']
valid_states = ['running', 'sleeping', 'disk_sleep', 'zombie', 'stopped', 
                'tracing_stop', 'dead', 'wakekill', 'waking', 'parked', 
                'idle', 'unknown']
for p in processes:
    assert p['state'] in valid_states, f'Invalid state: {p[\\\"state\\\"]}'
    # 验证不使用单字符
    assert p['state'] not in ['R', 'S', 'D', 'Z', 'T', 't', 'X', 'I']
\""

# 测试12: Schema定义完整性
test_case "Schema定义完整性" "$PS --schema-version | python3 -c \"
import sys, json
schema = json.load(sys.stdin)
assert schema['name'] == 'process_info'
assert schema['version'] == '1.0.0'
assert 'fields' in schema
fields = schema['fields']
# 验证关键字段
assert 'pid' in fields
assert 'ppid' in fields
assert 'comm' in fields
assert 'state' in fields
assert 'vsize_bytes' in fields
assert 'rss_bytes' in fields
assert 'cpu_ticks' in fields
# 验证字段包含类型和单位
assert fields['pid']['type'] == 'integer'
assert fields['vsize_bytes']['unit'] == 'bytes'
assert fields['rss_bytes']['unit'] == 'bytes'
assert fields['cpu_ticks']['unit'] == 'ticks'
\""

echo
echo "--- 兼容性测试 ---"
echo

# 测试13: 默认模式输出格式
test_case "默认模式输出格式" "$PS -p 1 | grep -q 'PID.*TTY.*TIME.*CMD'"

# 测试14: 多进程JSON输出
test_case "多进程JSON输出" "$PS --json -e | python3 -c \"
import sys, json
data = json.load(sys.stdin)
processes = data['data']['processes']
assert len(processes) > 0, 'Should have at least one process'
\""

echo
echo "=== 测试结果汇总 ==="
echo -e "通过: ${GREEN}$PASSED${NC}"
echo -e "失败: ${RED}$FAILED${NC}"
echo

if [ $FAILED -eq 0 ]; then
    echo -e "${GREEN}所有测试通过!${NC}"
    exit 0
else
    echo -e "${RED}部分测试失败!${NC}"
    exit 1
fi
