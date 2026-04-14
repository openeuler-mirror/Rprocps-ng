#!/bin/bash

# 确保在 release 目录下执行
cargo build --release

# 准备测试命令字典，每个命令配置一个非交互且能快速返回的常用参数
declare -A CMDS
CMDS=(
    ["free"]="-h"
    ["uptime"]=""
    ["vmstat"]="1 1"
    ["w"]=""
    ["ps"]="aux"
    ["top"]="-b -n 1"
    ["sysctl"]="-a"
    ["pmap"]="1"
    ["pwdx"]="1"
    ["pidof"]="systemd"
    ["pgrep"]="systemd"
    ["pkill"]="-0 systemd"
    ["kill"]="-0 1"
    ["skill"]="-0 systemd"
    ["snice"]="-n 0 1"
    ["slabtop"]="-o"
    # tload 和 watch 主要是无限循环监控工具，我们使用 -V 测其启动和解析速度
    ["tload"]="-V"
    ["watch"]="-V"
)

echo "| 工具 | 测试命令 | 系统原生 (C) | Rprocps-ng (Rust) | 对比结果 |"
echo "| --- | --- | --- | --- | --- |"

for tool in "${!CMDS[@]}"; do
    args="${CMDS[$tool]}"
    
    sys_path=$(which $tool 2>/dev/null)
    if [ -z "$sys_path" ]; then
        sys_path="/sbin/$tool"
    fi
    
    if [ ! -x "$sys_path" ]; then
        sys_path="/usr/sbin/$tool"
    fi

    if [ -x "$sys_path" ] && [ -x "target/release/$tool" ]; then
        # 运行 hyperfine 并提取 json 数据
        # 这里重定向 stdout 到 /dev/null 以防屏幕刷屏
        ./hyperfine -N -i --warmup 3 -r 20 --export-json "res_${tool}.json" "$sys_path $args >/dev/null" "target/release/$tool $args >/dev/null" > /dev/null 2>&1
        
        if [ -f "res_${tool}.json" ]; then
            # 解析 json
            sys_mean=$(cat "res_${tool}.json" | grep -oP '"mean":\s*([0-9.]+)' | head -n 1 | awk -F':' '{printf "%.2f", $2 * 1000}')
            rust_mean=$(cat "res_${tool}.json" | grep -oP '"mean":\s*([0-9.]+)' | tail -n 1 | awk -F':' '{printf "%.2f", $2 * 1000}')
            
            if (( $(echo "$sys_mean < $rust_mean" | bc -l) )); then
                cmp="原生快"
            else
                cmp="Rust快"
            fi
            
            echo "| \`$tool\` | \`$tool $args\` | ~${sys_mean}ms | ~${rust_mean}ms | $cmp |"
        fi
    fi
done

# 清理临时文件
rm -f res_*.json
