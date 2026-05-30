#!/bin/bash

# SSH 隧道脚本 - 本地端口转发

echo "=== SSH 隧道 - 本地端口转发 ==="
echo

# 读取 SSH 服务器信息
read -p "请输入 SSH 服务器地址 (如: user@192.168.1.100): " SSH_HOST
read -p "请输入 SSH 端口 (默认 22): " SSH_PORT
SSH_PORT=${SSH_PORT:-22}

# 读取端口转发信息
read -p "请输入本地端口 (如: 3306): " LOCAL_PORT
read -p "请输入目标地址 (如: localhost 或 10.0.0.1): " DEST_HOST
read -p "请输入目标端口 (如: 3306): " DEST_PORT

echo
echo "正在建立 SSH 隧道..."
echo "本地端口: $LOCAL_PORT -> 目标: $DEST_HOST:$DEST_PORT"
echo "SSH 服务器: $SSH_HOST:$SSH_PORT"
echo
echo "按 Ctrl+C 断开连接"
echo

# 建立 SSH 隧道
ssh -L "${LOCAL_PORT}:${DEST_HOST}:${DEST_PORT}" -p "$SSH_PORT" "$SSH_HOST"