#!/usr/bin/env bash

# rprocps-switch
# 用于在生产环境中一键启用/禁用 Rprocps-ng 替代系统原生 procps-ng 工具

set -e

PROD_DIR="/usr/local/rprocps-ng/bin"
LINK_DIR="/usr/local/rprocps-ng/links"
PROFILE_SCRIPT="/etc/profile.d/rprocps-ng.sh"

# 支持的所有工具列表
TOOLS=(
    "free"
    "kill"
    "pgrep"
    "pidof"
    "pkill"
    "pmap"
    "ps"
    "pwdx"
    "skill"
    "slabtop"
    "snice"
    "sysctl"
    "tload"
    "top"
    "uptime"
    "vmstat"
    "w"
    "watch"
)

print_help() {
    echo "用法: rprocps-switch [enable|disable|status]"
    echo ""
    echo "选项:"
    echo "  enable   - 启用 Rprocps-ng，将替换原生 procps-ng 工具"
    echo "  disable  - 禁用 Rprocps-ng，恢复原生 procps-ng 工具"
    echo "  status   - 检查当前启用状态"
}

check_root() {
    if [ "$EUID" -ne 0 ]; then
        echo "错误: 请使用 root 权限运行此脚本 (例如: sudo rprocps-switch ...)"
        exit 1
    fi
}

do_enable() {
    check_root

    if [ ! -d "$PROD_DIR" ]; then
        echo "错误: 找不到 Rprocps-ng 安装目录 ($PROD_DIR)"
        exit 1
    fi

    echo "==> 正在准备 Rprocps-ng 软链接..."
    if [ -d "$LINK_DIR" ]; then
        if ! rm -rf "$LINK_DIR" 2>/dev/null; then
            echo "警告: 无法完全清理旧的软链接目录 ($LINK_DIR)"
        fi
    fi

    if ! mkdir -p "$LINK_DIR" 2>/dev/null; then
        echo "错误: 无法创建软链接目录 ($LINK_DIR)，请检查权限或路径"
        exit 1
    fi

    local link_count=0
    for tool in "${TOOLS[@]}"; do
        if [ -f "${PROD_DIR}/${tool}" ]; then
            if ! ln -sf "${PROD_DIR}/${tool}" "${LINK_DIR}/${tool}"; then
                echo "警告: 无法创建 ${tool} 的软链接"
                continue
            fi
            link_count=$((link_count + 1))
        fi
    done
    echo "    成功创建 ${link_count} 个命令软链接到 ${LINK_DIR}。"

    echo "==> 正在配置全局环境变量..."
    cat > "$PROFILE_SCRIPT" << 'EOF'
# Rprocps-ng 环境变量配置 (由 rprocps-switch 自动生成)
# 将 Rprocps-ng 的命令优先级置于系统命令之前
if ! echo "$PATH" | grep -Eq "(^|:)/usr/local/rprocps-ng/links(:|$)"; then
    export PATH="/usr/local/rprocps-ng/links:$PATH"
fi
EOF
    chmod 644 "$PROFILE_SCRIPT"

    echo "✅ Rprocps-ng 已全局启用！"
    echo "⚠️ 注意: 环境变量更改对当前已打开的终端不生效。"
    echo "        请重新登录终端，或者在当前终端执行 'source /etc/profile' 即可生效。"
}

do_disable() {
    check_root

    echo "==> 正在移除 Rprocps-ng 全局配置..."
    if [ -f "$PROFILE_SCRIPT" ]; then
        rm -f "$PROFILE_SCRIPT"
        echo "    已移除 /etc/profile.d/rprocps-ng.sh"
    fi

    if [ -d "$LINK_DIR" ]; then
        rm -rf "$LINK_DIR"
        echo "    已清理软链接目录"
    fi

    echo "✅ Rprocps-ng 已全局禁用！系统将恢复使用原生 procps-ng 工具。"
    echo "⚠️ 注意: 请重新登录终端，或者在当前终端手动执行 'export PATH=\$(echo \$PATH | sed -e \"s|/usr/local/rprocps-ng/links:||\")' 即可生效。"
}

do_status() {
    if [ -f "$PROFILE_SCRIPT" ] && [ -d "$LINK_DIR" ]; then
        echo "当前状态: [已启用]"
        echo "配置文件: $PROFILE_SCRIPT"
        echo "软链接目录: $LINK_DIR"
        
        # 检查当前 PATH 是否生效
        if echo "$PATH" | grep -Eq "(^|:)/usr/local/rprocps-ng/links(:|$)"; then
            echo "当前终端: PATH 变量已生效"
            echo "测试 ps:  $(which ps 2>/dev/null)"
        else
            echo "当前终端: PATH 变量未生效 (请执行 'source /etc/profile')"
        fi
    else
        echo "当前状态: [已禁用]"
    fi
}

case "$1" in
    enable)
        do_enable
        ;;
    disable)
        do_disable
        ;;
    status)
        do_status
        ;;
    *)
        print_help
        exit 1
        ;;
esac
