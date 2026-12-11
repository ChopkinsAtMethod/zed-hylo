use std::io::Write;
use std::process::{Command, Output, Stdio};

#[test]
fn prints_ascii_and_utf8() {
    let output = Command::new(env!("CARGO_BIN_EXE_hylo-smoke"))
        .output()
        .expect("start the Hylo app");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, "Hello, Hylo!\ncafé\n5\n".as_bytes());
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn runs_the_hylo_byte_count_checks() {
    let output = Command::new(env!("CARGO_BIN_EXE_hylo-smoke-checks"))
        .output()
        .expect("start the Hylo checks");

    assert!(output.status.success(), "{output:?}");
}

#[test]
fn echoes_utf8_lines_from_stdin() {
    let output = echo(b" caf\xc3\xa9 \r\n\nlast");

    assert!(output.status.success(), "{output:?}");
    assert_eq!(output.stdout, " café \n\nlast\n".as_bytes());
    assert!(output.stderr.is_empty(), "{output:?}");
}

#[test]
fn reports_invalid_utf8_as_a_read_failure() {
    let output = echo(b"\xff\n");

    assert_eq!(output.status.code(), Some(1), "{output:?}");
    assert!(output.stdout.is_empty(), "{output:?}");
}

fn echo(input: &[u8]) -> Output {
    let mut child = Command::new(env!("CARGO_BIN_EXE_hylo-text-echo"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("start the Hylo echo app");
    child
        .stdin
        .take()
        .expect("open echo stdin")
        .write_all(input)
        .expect("write echo input");
    child.wait_with_output().expect("read echo output")
}
