//! 进程树构建和遍历功能
//!
//! 提供构建和遍历进程树的功能，支持多种遍历策略。

use crate::v2::{Error, ProcInfo, Result};
use crate::v2::items::Ppid;
use std::collections::HashMap;

/// 进程树节点
#[derive(Debug, Clone)]
pub struct ProcessNode {
    /// 进程PID
    pub pid: i32,
    
    /// 父进程PID
    pub ppid: i32,
    
    /// 子进程列表
    pub children: Vec<ProcessNode>,
}

impl ProcessNode {
    /// 创建新的进程节点
    pub fn new(pid: i32, ppid: i32) -> Self {
        Self {
            pid,
            ppid,
            children: Vec::new(),
        }
    }
    
    /// 添加子进程
    pub fn add_child(&mut self, child: ProcessNode) {
        self.children.push(child);
    }
    
    /// 获取子进程数量
    pub fn child_count(&self) -> usize {
        self.children.len()
    }
    
    /// 递归计算后代进程总数
    pub fn descendant_count(&self) -> usize {
        let mut count = self.children.len();
        for child in &self.children {
            count += child.descendant_count();
        }
        count
    }
    
    /// 获取树的深度
    pub fn depth(&self) -> usize {
        if self.children.is_empty() {
            0
        } else {
            1 + self.children.iter()
                .map(|c| c.depth())
                .max()
                .unwrap_or(0)
        }
    }
    
    /// 查找指定PID的节点
    pub fn find(&self, pid: i32) -> Option<&ProcessNode> {
        if self.pid == pid {
            return Some(self);
        }
        
        for child in &self.children {
            if let Some(node) = child.find(pid) {
                return Some(node);
            }
        }
        
        None
    }
    
    /// 前序遍历（父节点 -> 子节点）
    pub fn preorder_traverse<F>(&self, f: &mut F)
    where
        F: FnMut(&ProcessNode),
    {
        f(self);
        for child in &self.children {
            child.preorder_traverse(f);
        }
    }
    
    /// 后序遍历（子节点 -> 父节点）
    pub fn postorder_traverse<F>(&self, f: &mut F)
    where
        F: FnMut(&ProcessNode),
    {
        for child in &self.children {
            child.postorder_traverse(f);
        }
        f(self);
    }
    
    /// 层序遍历（按层级）
    pub fn level_order_traverse<F>(&self, f: &mut F)
    where
        F: FnMut(&ProcessNode, usize),
    {
        self.level_order_traverse_helper(f, 0);
    }
    
    fn level_order_traverse_helper<F>(&self, f: &mut F, level: usize)
    where
        F: FnMut(&ProcessNode, usize),
    {
        f(self, level);
        for child in &self.children {
            child.level_order_traverse_helper(f, level + 1);
        }
    }
}

/// 进程树
#[derive(Debug)]
pub struct ProcessTree {
    /// 根节点（通常是init进程，PID=1）
    pub root: ProcessNode,
    
    /// PID到节点的映射（用于快速查找）
    #[allow(dead_code)]
    node_map: HashMap<i32, *const ProcessNode>,
}

impl ProcessTree {
    /// 从ProcInfo构建进程树
    pub fn build(info: &ProcInfo) -> Result<Self> {
        // 收集所有进程的PID和PPID
        let mut processes: Vec<(i32, i32)> = Vec::new();
        
        for process in info.processes()? {
            let pid = process.pid();
            let ppid = process.try_get::<Ppid>().unwrap_or(0);
            processes.push((pid, ppid));
        }
        
        // 按PID排序，确保父进程先处理
        processes.sort_by_key(|(pid, _)| *pid);
        
        // 构建节点映射
        let mut nodes: HashMap<i32, ProcessNode> = HashMap::new();
        for (pid, ppid) in &processes {
            nodes.insert(*pid, ProcessNode::new(*pid, *ppid));
        }
        
        // 构建父子关系
        let mut root_candidates: Vec<i32> = Vec::new();
        
        for (pid, ppid) in &processes {
            if *ppid == 0 || !nodes.contains_key(ppid) {
                // 没有父进程或父进程不存在，可能是根节点
                root_candidates.push(*pid);
            }
        }
        
        // 将子节点添加到父节点
        let mut orphans: Vec<ProcessNode> = Vec::new();
        
        for (pid, ppid) in processes {
            if ppid == 0 || !nodes.contains_key(&ppid) {
                continue;
            }
            
            if let Some(child) = nodes.remove(&pid) {
                if let Some(parent) = nodes.get_mut(&ppid) {
                    parent.add_child(child);
                } else {
                    orphans.push(child);
                }
            }
        }
        
        // 找到根节点（通常是PID=1）
        let root = if let Some(init_node) = nodes.remove(&1) {
            init_node
        } else if let Some(&first_root) = root_candidates.first() {
            nodes.remove(&first_root).ok_or(Error::ProcessNotFound(first_root))?
        } else {
            return Err(Error::Other("No root process found".into()));
        };
        
        // 将孤儿节点添加到根节点
        let mut root = root;
        for orphan in orphans {
            root.add_child(orphan);
        }
        
        Ok(Self {
            root,
            node_map: HashMap::new(),
        })
    }
    
    /// 查找指定PID的节点
    pub fn find(&self, pid: i32) -> Option<&ProcessNode> {
        self.root.find(pid)
    }
    
    /// 获取进程的所有祖先
    pub fn ancestors(&self, pid: i32) -> Vec<i32> {
        let mut ancestors = Vec::new();
        let mut current_pid = pid;
        
        while let Some(node) = self.find(current_pid) {
            if node.ppid == 0 || node.ppid == current_pid {
                break;
            }
            ancestors.push(node.ppid);
            current_pid = node.ppid;
        }
        
        ancestors
    }
    
    /// 获取进程的所有后代
    pub fn descendants(&self, pid: i32) -> Vec<i32> {
        let mut descendants = Vec::new();
        
        if let Some(node) = self.find(pid) {
            node.preorder_traverse(&mut |n| {
                if n.pid != pid {
                    descendants.push(n.pid);
                }
            });
        }
        
        descendants
    }
    
    /// 获取进程的直接子进程
    pub fn children(&self, pid: i32) -> Vec<i32> {
        if let Some(node) = self.find(pid) {
            node.children.iter().map(|c| c.pid).collect()
        } else {
            Vec::new()
        }
    }
    
    /// 获取进程的兄弟进程
    pub fn siblings(&self, pid: i32) -> Vec<i32> {
        if let Some(node) = self.find(pid) {
            if let Some(parent) = self.find(node.ppid) {
                return parent.children.iter()
                    .map(|c| c.pid)
                    .filter(|&p| p != pid)
                    .collect();
            }
        }
        Vec::new()
    }
    
    /// 计算两个进程的最近公共祖先
    pub fn lowest_common_ancestor(&self, pid1: i32, pid2: i32) -> Option<i32> {
        let ancestors1: std::collections::HashSet<_> = self.ancestors(pid1).into_iter().collect();
        
        for ancestor in self.ancestors(pid2) {
            if ancestors1.contains(&ancestor) {
                return Some(ancestor);
            }
        }
        
        None
    }
    
    /// 前序遍历整个树
    pub fn preorder_traverse<F>(&self, mut f: F)
    where
        F: FnMut(&ProcessNode),
    {
        self.root.preorder_traverse(&mut f);
    }
    
    /// 后序遍历整个树
    pub fn postorder_traverse<F>(&self, mut f: F)
    where
        F: FnMut(&ProcessNode),
    {
        self.root.postorder_traverse(&mut f);
    }
    
    /// 层序遍历整个树
    pub fn level_order_traverse<F>(&self, mut f: F)
    where
        F: FnMut(&ProcessNode, usize),
    {
        self.root.level_order_traverse(&mut f);
    }
    
    /// 获取树的统计信息
    pub fn stats(&self) -> TreeStats {
        let mut total_processes = 0;
        let mut max_depth = 0;
        let mut leaf_count = 0;
        
        self.level_order_traverse(|node, level| {
            total_processes += 1;
            max_depth = max_depth.max(level);
            if node.children.is_empty() {
                leaf_count += 1;
            }
        });
        
        TreeStats {
            total_processes,
            max_depth,
            leaf_count,
            root_pid: self.root.pid,
        }
    }
    
    /// 打印树结构（用于调试）
    pub fn print(&self) {
        self.print_node(&self.root, "", true);
    }
    
    fn print_node(&self, node: &ProcessNode, prefix: &str, is_last: bool) {
        let connector = if is_last { "└── " } else { "├── " };
        println!("{}{}{}", prefix, connector, node.pid);
        
        let new_prefix = format!("{}{}", prefix, if is_last { "    " } else { "│   " });
        
        for (i, child) in node.children.iter().enumerate() {
            let is_last_child = i == node.children.len() - 1;
            self.print_node(child, &new_prefix, is_last_child);
        }
    }
}

/// 进程树统计信息
#[derive(Debug, Clone)]
pub struct TreeStats {
    /// 总进程数
    pub total_processes: usize,
    
    /// 最大深度
    pub max_depth: usize,
    
    /// 叶子节点数
    pub leaf_count: usize,
    
    /// 根进程PID
    pub root_pid: i32,
}

#[cfg(test)]
mod tests {
    use super::*;
    
    #[test]
    fn test_process_node_creation() {
        let node = ProcessNode::new(1, 0);
        assert_eq!(node.pid, 1);
        assert_eq!(node.ppid, 0);
        assert_eq!(node.child_count(), 0);
    }
    
    #[test]
    fn test_process_node_add_child() {
        let mut parent = ProcessNode::new(1, 0);
        let child = ProcessNode::new(2, 1);
        parent.add_child(child);
        assert_eq!(parent.child_count(), 1);
    }
    
    #[test]
    fn test_process_node_depth() {
        let mut root = ProcessNode::new(1, 0);
        let mut child1 = ProcessNode::new(2, 1);
        let child2 = ProcessNode::new(3, 2);
        child1.add_child(child2);
        root.add_child(child1);
        
        assert_eq!(root.depth(), 2);
    }
    
    #[test]
    fn test_process_node_find() {
        let mut root = ProcessNode::new(1, 0);
        let mut child1 = ProcessNode::new(2, 1);
        let child2 = ProcessNode::new(3, 2);
        child1.add_child(child2);
        root.add_child(child1);
        
        assert!(root.find(1).is_some());
        assert!(root.find(2).is_some());
        assert!(root.find(3).is_some());
        assert!(root.find(999).is_none());
    }
    
    #[test]
    fn test_process_tree_build() {
        let info = ProcInfo::new();
        let tree = ProcessTree::build(&info);
        assert!(tree.is_ok());
        
        if let Ok(tree) = tree {
            let stats = tree.stats();
            assert!(stats.total_processes > 0);
            assert_eq!(stats.root_pid, 1);
        }
    }
    
    #[test]
    fn test_process_tree_find() {
        let info = ProcInfo::new();
        if let Ok(tree) = ProcessTree::build(&info) {
            // 应该能找到init进程
            assert!(tree.find(1).is_some());
        }
    }
    
    #[test]
    fn test_process_tree_children() {
        let info = ProcInfo::new();
        if let Ok(tree) = ProcessTree::build(&info) {
            let children = tree.children(1);
            // init进程应该有子进程
            assert!(!children.is_empty());
        }
    }
}