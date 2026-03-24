#!/usr/bin/env python3
"""
AI-Ready 容器进程输出解析示例

此脚本演示如何解析 rprocps 工具的 AI-Ready JSON 输出，
提取容器元数据并进行分析。
"""

import json
import sys
from collections import defaultdict
from datetime import datetime
from typing import Dict, List, Optional


class ContainerProcess:
    """容器进程数据模型"""
    
    def __init__(self, data: dict):
        self.pid = data.get('pid')
        self.command = data.get('command')
        self.user = data.get('user')
        self.container_id = data.get('container_id')
        self.container_runtime = data.get('container_runtime')
        self.pod_name = data.get('pod_name')
        self.namespace = data.get('namespace')
        self.cpu_percent = data.get('cpu_percent', 0.0)
        self.mem_percent = data.get('mem_percent', 0.0)
    
    @property
    def container_id_short(self) -> Optional[str]:
        """返回容器 ID 的短格式 (前 12 字符)"""
        if self.container_id:
            return self.container_id[:12]
        return None
    
    @property
    def is_containerized(self) -> bool:
        """判断进程是否运行在容器中"""
        return self.container_id is not None
    
    def __repr__(self):
        return (f"ContainerProcess(pid={self.pid}, command={self.command}, "
                f"container={self.container_id_short})")


class ProcessAnalyzer:
    """容器进程分析器"""
    
    def __init__(self, json_data: dict):
        self.schema_version = json_data.get('schema', {}).get('version')
        self.timestamp = json_data.get('timestamp')
        self.processes = [
            ContainerProcess(p) for p in json_data.get('processes', [])
        ]
    
    def get_containerized_processes(self) -> List[ContainerProcess]:
        """获取所有容器化进程"""
        return [p for p in self.processes if p.is_containerized]
    
    def get_host_processes(self) -> List[ContainerProcess]:
        """获取所有宿主机进程"""
        return [p for p in self.processes if not p.is_containerized]
    
    def group_by_container(self) -> Dict[str, List[ContainerProcess]]:
        """按容器 ID 分组进程"""
        groups = defaultdict(list)
        for process in self.get_containerized_processes():
            groups[process.container_id_short].append(process)
        return dict(groups)
    
    def group_by_pod(self) -> Dict[str, List[ContainerProcess]]:
        """按 Pod 名称分组进程"""
        groups = defaultdict(list)
        for process in self.get_containerized_processes():
            if process.pod_name:
                groups[process.pod_name].append(process)
        return dict(groups)
    
    def group_by_namespace(self) -> Dict[str, List[ContainerProcess]]:
        """按 Namespace 分组进程"""
        groups = defaultdict(list)
        for process in self.get_containerized_processes():
            if process.namespace:
                groups[process.namespace].append(process)
        return dict(groups)
    
    def get_runtime_stats(self) -> Dict[str, int]:
        """统计各容器运行时的进程数量"""
        stats = defaultdict(int)
        for process in self.get_containerized_processes():
            runtime = process.container_runtime or 'unknown'
            stats[runtime] += 1
        return dict(stats)
    
    def get_top_cpu_containers(self, limit: int = 5) -> List[tuple]:
        """获取 CPU 使用率最高的容器"""
        container_cpu = defaultdict(float)
        for process in self.get_containerized_processes():
            if process.container_id_short:
                container_cpu[process.container_id_short] += process.cpu_percent
        
        sorted_containers = sorted(
            container_cpu.items(),
            key=lambda x: x[1],
            reverse=True
        )
        return sorted_containers[:limit]
    
    def get_top_mem_containers(self, limit: int = 5) -> List[tuple]:
        """获取内存使用率最高的容器"""
        container_mem = defaultdict(float)
        for process in self.get_containerized_processes():
            if process.container_id_short:
                container_mem[process.container_id_short] += process.mem_percent
        
        sorted_containers = sorted(
            container_mem.items(),
            key=lambda x: x[1],
            reverse=True
        )
        return sorted_containers[:limit]


def print_summary(analyzer: ProcessAnalyzer):
    """打印分析摘要"""
    print("=" * 60)
    print("Container Process Analysis Summary")
    print("=" * 60)
    print(f"Timestamp: {analyzer.timestamp}")
    print(f"Schema Version: {analyzer.schema_version}")
    print()
    
    total = len(analyzer.processes)
    containerized = len(analyzer.get_containerized_processes())
    host = len(analyzer.get_host_processes())
    
    print(f"Total Processes: {total}")
    print(f"  - Containerized: {containerized} ({containerized/total*100:.1f}%)")
    print(f"  - Host: {host} ({host/total*100:.1f}%)")
    print()
    
    # 运行时统计
    print("Container Runtime Distribution:")
    runtime_stats = analyzer.get_runtime_stats()
    for runtime, count in sorted(runtime_stats.items(), key=lambda x: x[1], reverse=True):
        print(f"  - {runtime}: {count}")
    print()
    
    # 按容器分组
    print("Processes by Container:")
    container_groups = analyzer.group_by_container()
    for container_id, processes in list(container_groups.items())[:5]:
        print(f"  - {container_id}: {len(processes)} processes")
    if len(container_groups) > 5:
        print(f"  ... and {len(container_groups) - 5} more containers")
    print()
    
    # 按 Pod 分组
    pod_groups = analyzer.group_by_pod()
    if pod_groups:
        print("Processes by Pod:")
        for pod_name, processes in list(pod_groups.items())[:5]:
            print(f"  - {pod_name}: {len(processes)} processes")
        if len(pod_groups) > 5:
            print(f"  ... and {len(pod_groups) - 5} more pods")
        print()
    
    # 按 Namespace 分组
    ns_groups = analyzer.group_by_namespace()
    if ns_groups:
        print("Processes by Namespace:")
        for namespace, processes in sorted(ns_groups.items(), key=lambda x: len(x[1]), reverse=True):
            print(f"  - {namespace}: {len(processes)} processes")
        print()
    
    # Top CPU 容器
    top_cpu = analyzer.get_top_cpu_containers()
    if top_cpu:
        print("Top CPU Containers:")
        for container_id, cpu_percent in top_cpu:
            print(f"  - {container_id}: {cpu_percent:.1f}%")
        print()
    
    # Top 内存容器
    top_mem = analyzer.get_top_mem_containers()
    if top_mem:
        print("Top Memory Containers:")
        for container_id, mem_percent in top_mem:
            print(f"  - {container_id}: {mem_percent:.1f}%")
        print()


def export_to_csv(analyzer: ProcessAnalyzer, output_file: str):
    """导出为 CSV 格式"""
    import csv
    
    with open(output_file, 'w', newline='') as f:
        writer = csv.writer(f)
        writer.writerow([
            'PID', 'User', 'Command', 'Container ID', 'Runtime',
            'Pod Name', 'Namespace', 'CPU %', 'Memory %'
        ])
        
        for process in analyzer.processes:
            writer.writerow([
                process.pid,
                process.user,
                process.command,
                process.container_id_short or '',
                process.container_runtime or '',
                process.pod_name or '',
                process.namespace or '',
                process.cpu_percent,
                process.mem_percent
            ])
    
    print(f"✓ Exported to {output_file}")


def main():
    """主函数"""
    if len(sys.argv) < 2:
        print("Usage: parse-ai-ready.py <json-file> [--csv output.csv]")
        print()
        print("Example:")
        print("  ps --ai-ready --format json > processes.json")
        print("  ./parse-ai-ready.py processes.json")
        print("  ./parse-ai-ready.py processes.json --csv output.csv")
        sys.exit(1)
    
    json_file = sys.argv[1]
    
    # 读取 JSON 文件
    try:
        with open(json_file, 'r') as f:
            data = json.load(f)
    except FileNotFoundError:
        print(f"Error: File '{json_file}' not found")
        sys.exit(1)
    except json.JSONDecodeError as e:
        print(f"Error: Invalid JSON format: {e}")
        sys.exit(1)
    
    # 创建分析器
    analyzer = ProcessAnalyzer(data)
    
    # 打印摘要
    print_summary(analyzer)
    
    # 导出 CSV (如果指定)
    if '--csv' in sys.argv:
        csv_index = sys.argv.index('--csv')
        if csv_index + 1 < len(sys.argv):
            csv_file = sys.argv[csv_index + 1]
            export_to_csv(analyzer, csv_file)
    
    print("=" * 60)


if __name__ == '__main__':
    main()
