#!/bin/bash
# Docker 环境容器感知功能演示脚本

set -e

echo "=========================================="
echo "Container Awareness - Docker Demo"
echo "=========================================="
echo ""

# 检查 Docker 是否安装
if ! command -v docker &> /dev/null; then
    echo "Error: Docker is not installed"
    exit 1
fi

# 检查 rprocps 工具是否可用
# 优先使用项目内构建的二进制文件
PROJECT_ROOT=$(cd "$(dirname "$0")/../.." && pwd)
PS_BIN="$PROJECT_ROOT/target/debug/ps"

if [ -f "$PS_BIN" ]; then
    echo "✓ 使用项目构建的 ps: $PS_BIN"
    alias ps="$PS_BIN"
else
    if ! command -v ps &> /dev/null; then
        echo "Error: ps command not found"
        exit 1
    fi
    echo "! 警告: 未找到项目构建的 ps，使用系统自带 ps"
fi

# 定义 ps 调用函数以确保别名生效（或直接使用变量）
ps_cmd() {
    if [ -f "$PS_BIN" ]; then
        "$PS_BIN" "$@"
    else
        ps "$@"
    fi
}

echo "Step 1: 启动测试容器"
echo "----------------------------------------"

# 启动 nginx 容器
NGINX_CONTAINER=$(docker run -d --name rprocps-demo-nginx nginx:alpine)
echo "✓ 启动 nginx 容器: ${NGINX_CONTAINER:0:12}"

# 启动 redis 容器
REDIS_CONTAINER=$(docker run -d --name rprocps-demo-redis redis:alpine)
echo "✓ 启动 redis 容器: ${REDIS_CONTAINER:0:12}"

# 等待容器启动
sleep 2

echo ""
echo "Step 2: 使用 ps 显示容器信息"
echo "----------------------------------------"

# 显示所有进程的容器 ID (过滤显示 nginx 和 redis 容器进程)
echo "$ ps -eo pid,uid,comm,ctid | grep -E \"CTID|nginx|redis\""
ps_cmd -eo pid,uid,comm,ctid | grep -E "CTID|nginx|redis"

echo ""
echo "Step 3: 过滤特定容器的进程"
echo "----------------------------------------"

# 显示 nginx 容器的所有进程
echo "$ ps --container ${NGINX_CONTAINER:0:12}"
ps_cmd --container "${NGINX_CONTAINER:0:12}"

echo ""
echo "Step 4: 显示容器进程的详细信息"
echo "----------------------------------------"

# 显示 nginx 容器进程的 CPU 和内存使用
echo "$ ps --container ${NGINX_CONTAINER:0:12} -o pid,pcpu,pmem,comm,ctid"
ps_cmd --container "${NGINX_CONTAINER:0:12}" -o pid,pcpu,pmem,comm,ctid

echo ""
echo "Step 5: 使用 top 监控容器进程"
echo "----------------------------------------"

TOP_BIN="$PROJECT_ROOT/target/debug/top"
top_cmd() {
    if [ -f "$TOP_BIN" ]; then
        "$TOP_BIN" "$@"
    else
        top "$@"
    fi
}

echo "$ top -b -n 1 --show-container-id | grep -E \"CTID|nginx|redis\" | head -20"
top_cmd -b -n 1 --show-container-id 2>/dev/null | grep -E "CTID|nginx|redis" | head -20 || echo "Note: top may not support container columns yet"

echo ""
echo "Step 6: AI-Ready JSON 输出"
echo "----------------------------------------"

# 获取 nginx 容器主进程的 PID
NGINX_PID=$(docker inspect -f '{{.State.Pid}}' rprocps-demo-nginx)

echo "$ ps -p $NGINX_PID --json"
ps_cmd -p "$NGINX_PID" --json 2>/dev/null || echo "Note: JSON output failed"

echo ""
echo "Step 7: 清理测试容器"
echo "----------------------------------------"

docker stop rprocps-demo-nginx rprocps-demo-redis > /dev/null
docker rm rprocps-demo-nginx rprocps-demo-redis > /dev/null

echo "✓ 已清理测试容器"

echo ""
echo "=========================================="
echo "Demo 完成!"
echo "=========================================="
echo ""
echo "提示:"
echo "  - 使用 'ps -eo pid,comm,ctid' 显示容器 ID"
echo "  - 使用 'ps --container <id>' 过滤特定容器"
echo "  - 使用 'sudo ps ...' 获取所有进程的容器信息"
echo ""
