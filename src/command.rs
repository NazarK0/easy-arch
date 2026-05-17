use std::io::Write;
use std::process::Command;

mod error;
pub use error::CommandError;


pub fn run_cmd(cmd_parts: &[&str], output_file: Option<&str>, test_mode: bool) -> Result<(), CommandError> {
        if let Some(file) = output_file {
            run_command_with_output(cmd_parts, file, test_mode)?;
        } else {
            run_command(cmd_parts, test_mode)?;
        }

        Ok(())
    }


fn run_command(cmd_parts: &[&str], test_mode: bool) -> Result<(), CommandError> {
    println!("+ {}", cmd_parts.join(" "));

    if test_mode {
        return Ok(());
    }

    let mut cmd = Command::new(cmd_parts[0]);
    for part in &cmd_parts[1..] {
        cmd.arg(part);
    }
    
    let status = cmd.status()?;

    if !status.success() {
        return Err(CommandError::CommandFailed(format!(
            "{} exited with code: {:?}",
            cmd_parts[0],
            status.code()
        )));
    }

    Ok(())
}


pub fn run_command_with_output(
    cmd_parts: &[&str],
    output_file: &str,
    test_mode: bool,
) -> Result<(), CommandError> {
    println!("+ {} > {}", cmd_parts.join(" "), output_file);

    if test_mode {
        return Ok(());
    }

    let output = Command::new(cmd_parts[0]).args(&cmd_parts[1..]).output()?;

    if !output.status.success() {
        return Err(CommandError::CommandFailed(format!(
            "{} exited with code: {:?}",
            cmd_parts[0],
            output.status.code()
        )));
    }

    let mut file = std::fs::File::create(output_file)?;
    file.write_all(&output.stdout)?;

    Ok(())
}


/// Check if running as root
pub fn assert_root() -> Result<(), CommandError> {
    if nix::unistd::geteuid().as_raw() != 0 {
        return Err(CommandError::CommandFailed(
            "This script must be run as root.".to_string(),
        ));
    }
    Ok(())
}

/// Get partition prefix for device (e.g., "p" for nvme)
pub fn partition_prefix(device: &str) -> &str {
    if device.chars().last().map_or(false, |c| c.is_ascii_digit()) {
        "p"
    } else {
        ""
    }
}
