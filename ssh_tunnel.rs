use std::io::{self, Write};
use std::process::Command;

fn main() {
    println!("=== SSH 隧道 - 本地端口转发 ===");
    println!();

    // 读取 SSH 服务器信息
    let ssh_host = prompt("请输入 SSH 服务器地址 (如: user@192.168.1.100)");
    let ssh_port = prompt_with_default("请输入 SSH 端口 (默认 22)", "22");

    // 读取端口转发信息
    let local_port = prompt("请输入本地端口 (如: 3306)");
    let dest_host = prompt("请输入目标地址 (如: localhost 或 10.0.0.1)");
    let dest_port = prompt("请输入目标端口 (如: 3306)");

    println!();
    println!("正在建立 SSH 隧道...");
    println!("本地端口: {} -> 目标: {}:{}", local_port, dest_host, dest_port);
    println!("SSH 服务器: {}:{}", ssh_host, ssh_port);
    println!();
    println!("按 Ctrl+C 断开连接");
    println!();

    // 建立 SSH 隧道
    let mut cmd = Command::new("ssh");
    cmd.arg("-L")
       .arg(format!("{}:{}:{}", local_port, dest_host, dest_port))
       .arg("-p")
       .arg(&ssh_port)
       .arg(&ssh_host);

    // 执行 SSH 命令
    match cmd.spawn() {
        Ok(mut child) => {
            // 等待子进程结束
            let _ = child.wait();
        }
        Err(e) => {
            eprintln!("启动 SSH 失败: {}", e);
        }
    }
}

fn prompt(message: &str) -> String {
    print!("{}: ", message);
    io::stdout().flush().unwrap();
    read_line()
}

fn prompt_with_default(message: &str, default: &str) -> String {
    print!("{}: ", message);
    io::stdout().flush().unwrap();
    let input = read_line();
    if input.trim().is_empty() {
        default.to_string()
    } else {
        input
    }
}

fn read_line() -> String {
    let mut input = String::new();
    io::stdin().read_line(&mut input).unwrap();
    input.trim().to_string()
}