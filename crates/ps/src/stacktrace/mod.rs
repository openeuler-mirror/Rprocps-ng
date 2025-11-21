#![allow(dead_code)
]
use std::io::Write;
use std::process::{Command, Stdio};
use std::sync::OnceLock;

pub const INTERACTIVE: i32 = 0;
pub const STACK_TRACE: i32 = 1;

static STORED_PROG_NAME: OnceLock<String> = OnceLock::new();

pub fn init_stack_trace(prog_name: &str) {
    let _ = STORED_PROG_NAME.set(prog_name.to_string());
}

pub fn debug(method: i32, prog_name: &str) {
    match method {
        INTERACTIVE => {
            eprintln!("debug_stop");
            let _ = Command::new("gdb").arg(prog_name).arg(format!("{}", std::process::id())).status();
        }
        STACK_TRACE => {
            eprintln!("stack_trace");
            let mut child = match Command::new("gdb")
                .arg(prog_name)
                .arg(format!("{}", std::process::id()))
                .stdin(Stdio::piped())
                .stdout(Stdio::piped())
                .stderr(Stdio::piped())
                .spawn()
            {
                Ok(c) => c,
                Err(_) => {
                    eprintln!("exec failed");
                    return;
                }
            };
            if let Some(stdin) = child.stdin.as_mut() {
                let _ = stdin.write_all(b"backtrace\n");
                let _ = stdin.write_all(b"p x = 0\n");
                let _ = stdin.write_all(b"quit\n");
            }
            let mut out = String::new();
            if let Some(mut so) = child.stdout.take() {
                let _ = std::io::Read::read_to_string(&mut so, &mut out);
            }
            for line in out.lines() {
                if let Some(first) = line.chars().next() {
                    if first == '#' {
                        eprintln!("{}", line);
                    }
                }
            }
        }
        _ => {}
    }
}