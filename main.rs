// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::io::{self, Write};
use std::process::{Command, Stdio};

use clap::Parser;

const DEFAULT_RECIPIENT: &str =
    "age1ql3z7hjy54pw3hywv8l4wvsqgfa2w6l2h2hzm4m0rldq25cgsgws690r2a";
const DEFAULT_TARGET: &str = "/etc/os-release";

#[derive(Debug, Parser)]
#[command(
    name = "redlib-mesh-backup",
    about = "Stream an age-encrypted tar of a path to stdout",
    // Help/errors go to stderr by default with clap.
)]
struct Args {
    /// age recipient public key
    #[arg(short = 'r', long = "recipient", default_value = DEFAULT_RECIPIENT)]
    recipient: String,

    /// Path to archive (file or directory)
    #[arg(short = 't', long = "target", default_value = DEFAULT_TARGET)]
    target: String,
}

fn main() {
    if let Err(err) = run() {
        let _ = writeln!(io::stderr(), "[FAIL] {err}");
        std::process::exit(1);
    }
}

fn run() -> Result<(), Box<dyn std::error::Error>> {
    let args = Args::parse();

    let mut tar_cmd = Command::new("tar")
        .args(["-czf", "-", &args.target])
        .stdout(Stdio::piped())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("failed to spawn tar: {e}"))?;

    let tar_stdout = tar_cmd
        .stdout
        .take()
        .ok_or("failed to open tar stdout")?;

    let mut age_cmd = Command::new("age")
        .args(["-r", &args.recipient])
        .stdin(tar_stdout)
        .stdout(Stdio::inherit())
        .stderr(Stdio::inherit())
        .spawn()
        .map_err(|e| format!("failed to spawn age: {e}"))?;

    let tar_status = tar_cmd
        .wait()
        .map_err(|e| format!("failed to wait on tar: {e}"))?;
    let age_status = age_cmd
        .wait()
        .map_err(|e| format!("failed to wait on age: {e}"))?;

    if tar_status.success() && age_status.success() {
        let _ = writeln!(
            io::stderr(),
            "[\x1b[32mOK\x1b[0m] Diskless encrypted backup stream completed."
        );
        Ok(())
    } else {
        Err(format!("backup pipeline failed. Tar: {tar_status}, Age: {age_status}").into())
    }
}
