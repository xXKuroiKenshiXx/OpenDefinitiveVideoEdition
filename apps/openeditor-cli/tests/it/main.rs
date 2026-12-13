mod cli;
mod workflows;

fn openeditor_command() -> std::process::Command {
    let executable = std::env::var_os("NEXTEST_BIN_EXE_openeditor_cli").unwrap_or_else(|| env!("CARGO_BIN_EXE_openeditor-cli").into());
    std::process::Command::new(executable)
}

#[test]
fn cli_executable_is_resolved() {
    assert!(std::path::Path::new(openeditor_command().get_program()).is_file());
}
