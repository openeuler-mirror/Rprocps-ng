#!/bin/bash
# Kubernetes 环境容器感知功能演示脚本

set -e

echo "=========================================="
echo "Container Awareness - Kubernetes Demo"
echo "=========================================="
echo ""

# 检查 kubectl 是否安装
if ! command -v kubectl &> /dev/null; then
    echo "Error: kubectl is not installed"
    exit 1
fi

# 检查集群连接
if ! kubectl cluster-info &> /dev/null; then
    echo "Error: Cannot connect to Kubernetes cluster"
    exit 1
fi

echo "Step 1: 创建测试 Deployment"
echo "----------------------------------------"

# 创建 nginx deployment
cat <<EOF | kubectl apply -f -
apiVersion: apps/v1
kind: Deployment
metadata:
  name: rprocps-demo-nginx
  namespace: default
spec:
  replicas: 2
  selector:
    matchLabels:
      app: rprocps-demo-nginx
  template:
    metadata:
      labels:
        app: rprocps-demo-nginx
    spec:
      containers:
      - name: nginx
        image: nginx:alpine
        resources:
          limits:
            memory: "128Mi"
            cpu: "500m"
EOF

echo "✓ 已创建 nginx deployment"

# 等待 Pod 就绪
echo "等待 Pod 启动..."
kubectl wait --for=condition=ready pod -l app=rprocps-demo-nginx --timeout=60s

echo ""
echo "Step 2: 获取 Pod 信息"
echo "----------------------------------------"

kubectl get pods -l app=rprocps-demo-nginx -o wide

echo ""
echo "Step 3: 在节点上查看容器进程"
echo "----------------------------------------"

# 获取第一个 Pod 的节点名称
NODE=$(kubectl get pods -l app=rprocps-demo-nginx -o jsonpath='{.items[0].spec.nodeName}')
POD_NAME=$(kubectl get pods -l app=rprocps-demo-nginx -o jsonpath='{.items[0].metadata.name}')

echo "Pod: $POD_NAME"
echo "Node: $NODE"
echo ""

# 在节点上执行 ps 命令 (需要 SSH 访问或使用 kubectl debug)
echo "$ kubectl debug node/$NODE -it --image=alpine -- ps -eo pid,comm,pod,ns"
echo ""
echo "Note: 此命令需要在实际节点上执行 rprocps 工具"
echo "      如果您有节点 SSH 访问权限，可以运行:"
echo "      ssh $NODE 'ps -eo pid,comm,pod,ns | grep rprocps-demo'"

echo ""
echo "Step 4: 按 Namespace 过滤进程"
echo "----------------------------------------"

echo "$ ps --namespace default -eo pid,user,comm,pod,ns"
echo ""
echo "Note: 在节点上执行此命令将显示 default namespace 的所有容器进程"

echo ""
echo "Step 5: 按 Pod 名称过滤进程"
echo "----------------------------------------"

echo "$ ps --pod $POD_NAME -eo pid,user,comm,ctid,pod"
echo ""
echo "Note: 在节点上执行此命令将显示特定 Pod 的所有进程"

echo ""
echo "Step 6: AI-Ready JSON 输出示例"
echo "----------------------------------------"

cat <<'EOF'
在节点上执行以下命令获取 JSON 格式的容器进程信息:

$ ps --ai-ready --format json --namespace default > k8s-processes.json

输出示例:
{
  "schema": {
    "version": "1.0.0",
    "format": "process_list"
  },
  "timestamp": "2024-03-15T10:30:15Z",
  "processes": [
    {
      "pid": 12345,
      "command": "nginx",
      "user": "root",
      "container_id": "a1b2c3d4e5f6789012345678901234567890123456789012345678901234",
      "container_runtime": "containerd",
      "pod_name": "rprocps-demo-nginx-7d9c8b6f5-x4k2m",
      "namespace": "default"
    }
  ]
}
EOF

echo ""
echo "Step 7: 使用 DaemonSet 在所有节点上收集数据"
echo "----------------------------------------"

cat <<EOF | kubectl apply -f -
apiVersion: apps/v1
kind: DaemonSet
metadata:
  name: rprocps-collector
  namespace: kube-system
spec:
  selector:
    matchLabels:
      app: rprocps-collector
  template:
    metadata:
      labels:
        app: rprocps-collector
    spec:
      hostPID: true
      hostNetwork: true
      containers:
      - name: collector
        image: alpine:latest
        command: ["/bin/sh", "-c", "while true; do sleep 3600; done"]
        securityContext:
          privileged: true
        volumeMounts:
        - name: proc
          mountPath: /host/proc
          readOnly: true
      volumes:
      - name: proc
        hostPath:
          path: /proc
EOF

echo "✓ 已创建 rprocps-collector DaemonSet"
echo ""
echo "使用以下命令在任意节点上收集容器进程信息:"
echo "  kubectl exec -n kube-system -it <collector-pod> -- ps -eo pid,comm,pod,ns"

echo ""
echo "Step 8: 清理测试资源"
echo "----------------------------------------"

read -p "是否清理测试资源? (y/N) " -n 1 -r
echo
if [[ $REPLY =~ ^[Yy]$ ]]; then
    kubectl delete deployment rprocps-demo-nginx
    kubectl delete daemonset -n kube-system rprocps-collector
    echo "✓ 已清理测试资源"
else
    echo "保留测试资源，请手动清理:"
    echo "  kubectl delete deployment rprocps-demo-nginx"
    echo "  kubectl delete daemonset -n kube-system rprocps-collector"
fi

echo ""
echo "=========================================="
echo "Demo 完成!"
echo "=========================================="
echo ""
echo "提示:"
echo "  - 在 K8s 节点上使用 'ps -eo pid,comm,pod,ns' 显示 Pod 信息"
echo "  - 使用 'ps --namespace <ns>' 过滤特定 Namespace"
echo "  - 使用 'ps --pod <name>' 过滤特定 Pod"
echo "  - 使用 DaemonSet 在所有节点上部署监控工具"
echo ""
