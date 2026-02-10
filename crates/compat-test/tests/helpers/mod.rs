/// Test helper utilities for dynamic command testing

use std::path::PathBuf;

/// Types of ANSI escape sequences
#[derive(Debug, Clone, Copy)]
pub enum AnsiSequenceType {
    ClearScreen,
    CursorHome,
    CursorMove { row: usize, col: usize },
    CursorUp(usize),
    CursorDown(usize),
    CursorForward(usize),
    CursorBack(usize),
    ClearLine,
    ClearLineToEnd,
    ClearLineToStart,
}

/// Generate ANSI escape sequence string
pub fn generate_ansi_sequence(seq_type: AnsiSequenceType) -> String {
    match seq_type {
        AnsiSequenceType::ClearScreen => "\x1b[2J\x1b[H".to_string(),
        AnsiSequenceType::CursorHome => "\x1b[H".to_string(),
        AnsiSequenceType::CursorMove { row, col } => format!("\x1b[{};{}H", row, col),
        AnsiSequenceType::CursorUp(n) => format!("\x1b[{}A", n),
        AnsiSequenceType::CursorDown(n) => format!("\x1b[{}B", n),
        AnsiSequenceType::CursorForward(n) => format!("\x1b[{}C", n),
        AnsiSequenceType::CursorBack(n) => format!("\x1b[{}D", n),
        AnsiSequenceType::ClearLine => "\x1b[2K".to_string(),
        AnsiSequenceType::ClearLineToEnd => "\x1b[K".to_string(),
        AnsiSequenceType::ClearLineToStart => "\x1b[1K".to_string(),
    }
}

/// Generate a mock iteration output with ANSI sequences
pub fn generate_iteration_output(index: usize, include_ansi: bool) -> String {
    if include_ansi {
        format!(
            "{}Iteration {}\nTimestamp: {}\nData: test_data_{}",
            generate_ansi_sequence(AnsiSequenceType::ClearScreen),
            index,
            index * 1000,
            index
        )
    } else {
        format!(
            "Iteration {}\nTimestamp: {}\nData: test_data_{}",
            index,
            index * 1000,
            index
        )
    }
}

/// Generate multiple iterations
pub fn generate_iterations(count: usize, include_ansi: bool) -> Vec<String> {
    (0..count)
        .map(|i| generate_iteration_output(i, include_ansi))
        .collect()
}

/// Get path to mock dynamic command script
pub fn get_mock_script_path() -> PathBuf {
    let mut path = PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    path.push("tests/helpers/mock_dynamic_command.sh");
    path
}

/// Make the mock script executable (Unix only)
#[cfg(unix)]
pub fn ensure_mock_script_executable() -> std::io::Result<()> {
    use std::os::unix::fs::PermissionsExt;
    let path = get_mock_script_path();
    let mut perms = std::fs::metadata(&path)?.permissions();
    perms.set_mode(0o755);
    std::fs::set_permissions(&path, perms)?;
    Ok(())
}

#[cfg(not(unix))]
pub fn ensure_mock_script_executable() -> std::io::Result<()> {
    Ok(())
}
