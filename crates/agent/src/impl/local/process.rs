use std::collections::BTreeMap;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use std::time::Duration;

use thiserror::Error;
use wait_timeout::ChildExt;

#[derive(Debug, Clone)]
pub struct ProcessOutput {
    pub stdout: String,
    pub stderr: String,
    pub exit_code: Option<i32>,
    pub timed_out: bool,
}

#[derive(Debug, Error)]
pub enum ProcessError {
    #[error("failed to spawn process `{command}`: {source}")]
    Spawn {
        command: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to open stdin for process `{command}`")]
    MissingStdin { command: String },
    #[error("failed to write stdin for process `{command}`: {source}")]
    WriteStdin {
        command: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed while waiting for process `{command}`: {source}")]
    Wait {
        command: String,
        #[source]
        source: std::io::Error,
    },
    #[error("failed to collect output for process `{command}`: {source}")]
    Output {
        command: String,
        #[source]
        source: std::io::Error,
    },
}

pub fn run_process(
    command: &str,
    args: &[String],
    cwd: &Path,
    env: &BTreeMap<String, String>,
    stdin: &str,
    timeout: Option<Duration>,
) -> Result<ProcessOutput, ProcessError> {
    let mut child = Command::new(command)
        .args(args)
        .current_dir(cwd)
        .envs(env.iter())
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|source| ProcessError::Spawn {
            command: command.to_owned(),
            source,
        })?;

    let mut child_stdin = child
        .stdin
        .take()
        .ok_or_else(|| ProcessError::MissingStdin {
            command: command.to_owned(),
        })?;
    child_stdin
        .write_all(stdin.as_bytes())
        .map_err(|source| ProcessError::WriteStdin {
            command: command.to_owned(),
            source,
        })?;
    drop(child_stdin);

    let timed_out = match timeout {
        Some(timeout) => child
            .wait_timeout(timeout)
            .map_err(|source| ProcessError::Wait {
                command: command.to_owned(),
                source,
            })?
            .is_none(),
        None => false,
    };

    if timed_out {
        let _ = child.kill();
    }

    let output = child
        .wait_with_output()
        .map_err(|source| ProcessError::Output {
            command: command.to_owned(),
            source,
        })?;

    Ok(ProcessOutput {
        stdout: String::from_utf8_lossy(&output.stdout).into_owned(),
        stderr: String::from_utf8_lossy(&output.stderr).into_owned(),
        exit_code: output.status.code(),
        timed_out,
    })
}
