//! Offline TU117 PTX assembly through an explicitly selected `ptxas` binary.

use std::io::{self, Write};
use std::path::Path;
use std::process::{Command, ExitStatus, Stdio};

#[derive(Debug)]
pub enum AssembleError {
    InvalidOptimization,
    Io(io::Error),
    Rejected {
        status: ExitStatus,
        diagnostics: Vec<u8>,
    },
    InvalidOutput,
}

/// Compile PTX for SM75 to an owned cubin using the specified assembler.
///
/// Accepts optimization levels 0 through 4. The command runs offline and
/// requires no CUDA context. Output bytes follow the assembler's version.
pub fn assemble_sm75(
    assembler: &Path,
    source: &str,
    optimization: u8,
) -> Result<Vec<u8>, AssembleError> {
    let level = ["-O0", "-O1", "-O2", "-O3", "-O4"]
        .get(usize::from(optimization))
        .ok_or(AssembleError::InvalidOptimization)?;
    let mut child = Command::new(assembler)
        .args(["-arch", "sm_75", level, "-o", "/dev/stdout", "/dev/stdin"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(AssembleError::Io)?;
    let mut input = child.stdin.take().expect("piped assembler stdin");
    // Read stdout and stderr while feeding source so large inputs and
    // diagnostics cannot fill the two sides of the pipes and deadlock.
    let (output, written) = std::thread::scope(|scope| {
        let writer = scope.spawn(move || input.write_all(source.as_bytes()));
        (
            child.wait_with_output(),
            writer.join().expect("assembler input writer"),
        )
    });
    let output = output.map_err(AssembleError::Io)?;
    if !output.status.success() {
        return Err(AssembleError::Rejected {
            status: output.status,
            diagnostics: output.stderr,
        });
    }
    written.map_err(AssembleError::Io)?;
    if !output.stdout.starts_with(b"\x7fELF") {
        return Err(AssembleError::InvalidOutput);
    }
    Ok(output.stdout)
}
