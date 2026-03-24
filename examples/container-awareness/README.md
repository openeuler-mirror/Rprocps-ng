# Container Awareness 示例

本目录包含容器感知功能的演示脚本和使用示例。

## 文件说明

### docker-demo.sh

Docker 环境的演示脚本，展示如何使用 rprocps 工具监控 Docker 容器进程。

**功能**:
- 启动测试容器 (nginx, redis)
- 使用 `ps` 显示容器 ID
- 按容器 ID 过滤进程
- 显示容器进程的资源使用情况
- 生成 AI-Ready JSON 输出

**使用方法**:
```bash
chmod +x docker-demo.sh
./docker-demo.sh
```

**前置要求**:
- Docker 已安装并运行
- rprocps 工具已安装
- 具有运行 Docker 容器的权限

### kubernetes-demo.sh

Kubernetes 环境的演示脚本，展示如何在 K8s 集群中使用容器感知功能。

**功能**:
- 创建测试 Deployment
- 在节点上查看容器进程
- 按 Namespace 和 Pod 名称过滤进程
- 使用 DaemonSet 在所有节点上收集数据

**使用方法**:
```bash
chmod +x kubernetes-demo.sh
./kubernetes-demo.sh
```

**前置要求**:
- kubectl 已安装并配置
- 可以访问 Kubernetes 集群
- 具有创建 Deployment 和 DaemonSet 的权限

### parse-ai-ready.py

Python 脚本，用于解析和分析 AI-Ready JSON 输出。

**功能**:
- 解析 JSON 格式的进程信息
- 统计容器运行时分布
- 按容器、Pod、Namespace 分组进程
- 识别 CPU 和内存使用率最高的容器
- 导出为 CSV 格式

**使用方法**:
```bash
# 生成 JSON 输出
ps --ai-ready --format json > processes.json

# 分析 JSON 输出
chmod +x parse-ai-ready.py
./parse-ai-ready.py processes.json

# 导出为 CSV
./parse-ai-ready.py processes.json --csv output.csv
```

**前置要求**:
- Python 3.6+
- rprocps 工具支持 AI-Ready 模式

## 快速开始

### 1. Docker 环境测试

```bash
# 运行 Docker 演示
./docker-demo.sh

# 手动测试
docker run -d --name test-nginx nginx:alpine
ps -eo pid,comm,ctid | grep nginx
docker stop test-nginx && docker rm test-nginx
```

### 2. Kubernetes 环境测试

```bash
# 运行 K8s 演示
./kubernetes-demo.sh

# 手动测试 (在 K8s 节点上)
kubectl run test-pod --image=nginx
ps --namespace default -eo pid,comm,pod,ns
kubectl delete pod test-pod
```

### 3. AI-Ready 输出分析

```bash
# 收集进程信息
ps --ai-ready --format json > processes.json

# 分析输出
./parse-ai-ready.py processes.json

# 查看特定容器的进程
jq '.processes[] | select(.container_id != null)' processes.json
```

## 常见使用场景

### 场景 1: 查找占用资源的容器

```bash
# 按 CPU 使用率排序
ps -eo pid,pcpu,comm,ctid --sort=-pcpu | head -20

# 按内存使用率排序
ps -eo pid,pmem,comm,ctid --sort=-pmem | head -20
```

### 场景 2: 监控特定应用的容器

```bash
# 查找 nginx 相关的容器进程
ps -eo pid,comm,ctid,pod | grep nginx

# 监控特定 Pod
ps --pod nginx-deployment-7d9c -eo pid,pcpu,pmem,comm
```

### 场景 3: 审计容器安全

```bash
# 查找以 root 运行的容器进程
ps -eo pid,user,comm,ctid | grep "^.*root.*"

# 检查特定 Namespace 的进程
ps --namespace kube-system -eo pid,user,comm,pod
```

### 场景 4: 自动化监控

```bash
# 定期收集容器进程信息
while true; do
    ps --ai-ready --format json > "processes-$(date +%Y%m%d-%H%M%S).json"
    sleep 60
done

# 使用 Python 脚本分析
for file in processes-*.json; do
    ./parse-ai-ready.py "$file" --csv "${file%.json}.csv"
done
```

## 故障排查

### 问题 1: 容器列显示为空

**原因**: 权限不足或进程不在容器中

**解决**:
```bash
# 使用 sudo 运行
sudo ps -eo pid,comm,ctid

# 检查进程的 cgroup
cat /proc/[pid]/cgroup
```

### 问题 2: Pod 名称无法显示

**原因**: 不在 Kubernetes 环境或缺少挂载

**解决**:
```bash
# 检查 mountinfo
cat /proc/[pid]/mountinfo | grep kubelet

# 验证 Pod UID
cat /proc/[pid]/cgroup | grep pod
```

### 问题 3: 脚本执行失败

**原因**: 缺少依赖或权限不足

**解决**:
```bash
# 检查 Docker
docker version

# 检查 kubectl
kubectl version

# 检查 Python
python3 --version

# 添加执行权限
chmod +x *.sh *.py
```

## 扩展示例

### 集成到监控系统

```bash
# Prometheus exporter 示例
#!/bin/bash
while true; do
    ps --ai-ready --format json | \
    jq -r '.processes[] | select(.container_id != null) | 
           "container_cpu_percent{container=\"\(.container_id[:12])\",pod=\"\(.pod_name)\"} \(.cpu_percent)"'
    sleep 15
done
```

### 日志聚合

```bash
# 收集所有容器进程的日志
ps --ai-ready --format json | \
jq -r '.processes[] | select(.container_id != null) | .container_id[:12]' | \
while read container_id; do
    docker logs "$container_id" > "logs-${container_id}.txt"
done
```

## 参考资料

- [用户文档](../../docs/CONTAINER_AWARENESS.md)
- [开发者文档](../../docs/CONTAINER_AWARENESS_DEV.md)
- [设计文档](../../.kiro/specs/container-awareness/design.md)

## 贡献

欢迎提交新的示例脚本和使用场景！请确保:
- 脚本包含清晰的注释
- 提供使用说明和前置要求
- 测试脚本在目标环境中正常工作
