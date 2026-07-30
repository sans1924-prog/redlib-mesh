// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at https://mozilla.org/MPL/2.0/.

use std::env;
use std::process::{Command, Stdio};

fn main() {
    // 1. Accept the recipient key from CI arguments, fallback to hardcoded if not provided.
    let args: Vec<String> = env::args().collect();
    let recipient_pubkey = if args.len() >= 3 && args[1] == "--recipient" {
        args[2].clone()
    } else {
        "age1ql3z7hjy54pw3hywv8l4wvsqgfa2w6l2h2hzm4m0rldq25cgsgws690r2a".to_string()
    };

    // Notice: We completely removed the std::fs module and directory creation.
    // The environment remains perfectly stateless.

    // 2. Spawn 'tar' to stream output to stdout (-czf -)
    // FIXED: Changed target from /etc/nginx/nginx.conf to /etc/os-release
    let mut tar_cmd = Command::new("tar")
        .args(["-czf", "-", "/etc/os-release"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn tar command");

    let tar_stdout = tar_cmd.stdout.take().expect("Failed to open tar stdout");

    // 3. Spawn 'age' to encrypt the stream.
    // We removed the "-o target_file" arguments. 
    // By using Stdio::inherit(), the ciphertext streams directly out of the Rust binary's stdout.
    let mut age_cmd = Command::new("age")
        .args(["-r", &recipient_pubkey])
        .stdin(tar_stdout)          // Takes plaintext directly from tar's stdout via pipe
        .stdout(Stdio::inherit())   // Pushes ciphertext directly to Go Orchestrator via pipe
        .spawn()
        .expect("Failed to spawn age command");

    // 4. Check exit statuses gracefully
    let tar_status = tar_cmd.wait().expect("Failed to wait on tar");
    let age_status = age_cmd.wait().expect("Failed to wait on age");

    // 5. Use eprintln! (stderr) for logging so it doesn't corrupt the stdout ciphertext stream
    if tar_status.success() && age_status.success() {
        eprintln!("[\x1b[32mOK\x1b[0m] Diskless encrypted backup stream completed.");
    } else {
        eprintln!("[\x1b[31mFAIL\x1b[0m] Backup pipeline failed. Tar: {}, Age: {}", tar_status, age_status);
        std::process::exit(1);
    }
}
