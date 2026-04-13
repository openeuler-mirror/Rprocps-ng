#!/bin/bash
# 
# Rprocps-ng 快速编译脚本
# 

set -e

echo "======================================"
echo "    开始编译 Rprocps-ng (Release)     "
echo "======================================"

# 检查是否安装了 cargo
if ! command -v cargo &> /dev/null; then
    echo "错误: 未找到 cargo。请先安装 Rust (https://rustup.rs/)"
    exit 1
fi

# 开始编译
echo "[1/2] 正在执行 cargo build --release..."
cargo build --release

echo ""
echo "[2/2] 编译完成！生成的二进制文件列表及其大小："
echo "--------------------------------------"

# 检查编译产物是否存在
if [ ! -d "target/release" ]; then
    echo "错误: 编译产物目录 target/release 不存在"
    exit 1
fi

# 统计大小并格式化输出
# 只查找可执行文件，排除隐藏文件、目录、.so、.d 等中间产物
find target/release/ -maxdepth 1 -type f -executable | \
    grep -v -E '\.(so|d|rlib|rmeta)$' | \
    xargs ls -lh | \
    awk '{print $5, $9}' | \
    sed 's|target/release/||' | \
    sort -h

echo "--------------------------------------"
echo "所有工具均已就绪，位于 target/release/ 目录下。"
