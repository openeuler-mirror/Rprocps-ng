# compat-test

Compatibility testing framework for procps-ng tools.

## Features

- **Four Comparison Modes**: StdoutExact, StdoutFiltered, StderrExact, ExitCode
- **Flexible Filter System**: Handle dynamic values in command output
- **Simple API**: Easy to use and integrate
- **Reusable**: Can be used by any procps-ng tool

## Usage

Add to your `Cargo.toml`:

```toml
[dev-dependencies]
compat-test = { path = "../compat-test" }
```

Example test:

```rust
use compat_test::{CompareMode, Comparator, CommandResult, FilterRule};

#[test]
fn test_command_compat() {
    let our_result = CommandResult {
        stdout: "output".to_string(),
        stderr: String::new(),
        exit_code: 0,
    };
    
    let system_result = CommandResult {
        stdout: "output".to_string(),
        stderr: String::new(),
        exit_code: 0,
    };
    
    let comparator = Comparator::new(vec![]);
    let result = comparator.compare(
        &our_result,
        &system_result,
        &[CompareMode::ExitCode, CompareMode::StdoutExact],
    );
    
    assert!(result.is_success(), "{}", 
        result.error_message("test_command_compat", &[]));
}
```

## License

MIT OR Apache-2.0
