use insta_cmd::assert_cmd_snapshot;
use std::path::Path;

mod common_settings;

#[test]
fn basic() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("basic.rs");
    let log = Path::new("tests")
        .join("resources")
        .join("rust")
        .join("basic.log");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.to_str().expect("test case log path is valid"))
        .arg("-f")
        .arg(r#"\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z \w+ \w+\]\s+(?<body>.*)"#);

    assert_cmd_snapshot!(cmd.cmd);
    Ok(())
}

#[test]
fn source_to_logs_summary() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("basic.rs");
    let log = Path::new("tests")
        .join("resources")
        .join("rust")
        .join("basic.log");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.to_str().expect("test case log path is valid"))
        .arg("-f")
        .arg(r#"\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z \w+ \w+\]\s+(?<body>.*)"#)
        .arg("--summary");

    assert_cmd_snapshot!(cmd.cmd);
    Ok(())
}

#[test]
fn summary_no_matches() -> Result<(), Box<dyn std::error::Error>> {
    let log = tempfile::NamedTempFile::new()?;
    std::fs::write(log.path(), b"[2024-05-09T19:58:53Z DEBUG basic] Hello world")?;

    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("basic.rs");

    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.path())
        .arg("-f")
        .arg(r#"\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z \w+ \w+\]\s+(?<body>.*)"#)
        .arg("--summary");

    assert_cmd_snapshot!(cmd.cmd);
    Ok(())
}

#[test]
fn summary_fails_on_invalid_utf8() -> Result<(), Box<dyn std::error::Error>> {
    let log = tempfile::NamedTempFile::new()?;
    std::fs::write(log.path(), b"Hello from main\n\xff\n")?;

    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("basic.rs");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.path())
        .arg("--summary");

    let output = cmd.cmd.output()?;
    assert!(!output.status.success());
    assert!(output.stdout.is_empty(), "partial summary was emitted");
    assert!(String::from_utf8_lossy(&output.stderr).contains("unable to read line 2"));
    Ok(())
}

#[test]
fn summary_on_empty_log() -> Result<(), Box<dyn std::error::Error>> {
    let log = tempfile::NamedTempFile::new()?;
    std::fs::write(log.path(), b"")?;

    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("basic.rs");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.path())
        .arg("--summary");

    assert_cmd_snapshot!(cmd.cmd);
    Ok(())
}

#[test]
fn summary_fails_on_bad_format() -> Result<(), Box<dyn std::error::Error>> {
    let log = Path::new("tests")
        .join("resources")
        .join("rust")
        .join("basic.log");

    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("basic.rs");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.to_str().expect("test case log path is valid"))
        .arg("-f")
        .arg(r"^NOT_PRESENT (?<body>.*)$")
        .arg("--summary");

    let output = cmd.cmd.output()?;
    assert!(!output.status.success());
    assert!(output.stdout.is_empty(), "partial summary was emitted");
    assert!(String::from_utf8_lossy(&output.stderr).contains("no log messages"));
    Ok(())
}

#[test]
fn stack() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("stack.rs");
    let log = Path::new("tests")
        .join("resources")
        .join("rust")
        .join("stack.log");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.to_str().expect("test case log path is valid"))
        .arg("-f")
        .arg(r#"\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z \w+ \w+\]\s+(?<body>.*)"#)
        .arg("-s")
        .arg("1");

    assert_cmd_snapshot!(cmd.cmd);
    Ok(())
}

#[test]
fn invalid_source_path() -> Result<(), Box<dyn std::error::Error>> {
    let mut cmd = common_settings::CommandGuard::new()?;
    let source = Path::new("examples").join("stack.r");
    let log = Path::new("tests")
        .join("resources")
        .join("rust")
        .join("stack.log");
    cmd.arg("-d")
        .arg(source.to_str().expect("test case path is valid"))
        .arg("-l")
        .arg(log.to_str().expect("test case log path is valid"))
        .arg("-f")
        .arg(r#"\[\d{4}-\d{2}-\d{2}T\d{2}:\d{2}:\d{2}Z \w+ \w+\]\s+(?<body>.*)"#)
        .arg("-s")
        .arg("1");

    assert_cmd_snapshot!(cmd.cmd);
    Ok(())
}
