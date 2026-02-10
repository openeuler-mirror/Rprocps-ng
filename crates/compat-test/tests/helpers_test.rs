//! Tests for test helper utilities

mod helpers;

use helpers::{
    generate_ansi_sequence, generate_iteration_output, generate_iterations, AnsiSequenceType,
};

#[test]
fn test_generate_clear_screen() {
    let seq = generate_ansi_sequence(AnsiSequenceType::ClearScreen);
    assert_eq!(seq, "\x1b[2J\x1b[H");
}

#[test]
fn test_generate_cursor_home() {
    let seq = generate_ansi_sequence(AnsiSequenceType::CursorHome);
    assert_eq!(seq, "\x1b[H");
}

#[test]
fn test_generate_cursor_move() {
    let seq = generate_ansi_sequence(AnsiSequenceType::CursorMove { row: 5, col: 10 });
    assert_eq!(seq, "\x1b[5;10H");
}

#[test]
fn test_generate_cursor_up() {
    let seq = generate_ansi_sequence(AnsiSequenceType::CursorUp(3));
    assert_eq!(seq, "\x1b[3A");
}

#[test]
fn test_generate_cursor_down() {
    let seq = generate_ansi_sequence(AnsiSequenceType::CursorDown(2));
    assert_eq!(seq, "\x1b[2B");
}

#[test]
fn test_generate_cursor_forward() {
    let seq = generate_ansi_sequence(AnsiSequenceType::CursorForward(5));
    assert_eq!(seq, "\x1b[5C");
}

#[test]
fn test_generate_cursor_back() {
    let seq = generate_ansi_sequence(AnsiSequenceType::CursorBack(4));
    assert_eq!(seq, "\x1b[4D");
}

#[test]
fn test_generate_clear_line() {
    let seq = generate_ansi_sequence(AnsiSequenceType::ClearLine);
    assert_eq!(seq, "\x1b[2K");
}

#[test]
fn test_generate_clear_line_to_end() {
    let seq = generate_ansi_sequence(AnsiSequenceType::ClearLineToEnd);
    assert_eq!(seq, "\x1b[K");
}

#[test]
fn test_generate_clear_line_to_start() {
    let seq = generate_ansi_sequence(AnsiSequenceType::ClearLineToStart);
    assert_eq!(seq, "\x1b[1K");
}

#[test]
fn test_generate_iteration_output() {
    let output = generate_iteration_output(0, false);
    assert!(output.contains("Iteration 0"));
    assert!(output.contains("Timestamp: 0"));
    assert!(output.contains("Data: test_data_0"));
}

#[test]
fn test_generate_iteration_output_with_ansi() {
    let output = generate_iteration_output(1, true);
    assert!(output.contains("\x1b[2J\x1b[H"));
    assert!(output.contains("Iteration 1"));
}

#[test]
fn test_generate_iterations() {
    let iterations = generate_iterations(3, false);
    assert_eq!(iterations.len(), 3);
    assert!(iterations[0].contains("Iteration 0"));
    assert!(iterations[1].contains("Iteration 1"));
    assert!(iterations[2].contains("Iteration 2"));
}

#[test]
fn test_generate_iterations_with_ansi() {
    let iterations = generate_iterations(2, true);
    assert_eq!(iterations.len(), 2);
    for iteration in iterations {
        assert!(iteration.contains("\x1b[2J\x1b[H"));
    }
}

#[test]
#[cfg(unix)]
fn test_mock_script_exists() {
    use helpers::get_mock_script_path;
    let path = get_mock_script_path();
    assert!(path.exists(), "Mock script should exist at {:?}", path);
}

#[test]
#[cfg(unix)]
fn test_ensure_mock_script_executable() {
    use helpers::ensure_mock_script_executable;
    let result = ensure_mock_script_executable();
    assert!(result.is_ok(), "Should be able to make script executable");
}
