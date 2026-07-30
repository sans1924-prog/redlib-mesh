use std::process::{Command, Stdio};
use std::path::Path;

fn main() {
    let backup_dir = "/var/backups/redlib";
    let target_file = format!("{}/configs.tar.gz.age", backup_dir);
    
    // Use an age public key (recipient). 
    // The node can encrypt, but ONLY you hold the private key to decrypt.
    let recipient_pubkey = "age1ql3z7hjy54pw3hywv8l4wvsqgfa2w6l2h2hzm4m0rldq25cgsgws690r2a";

    // 1. Ensure directory exists safely
    if let Err(e) = std::fs::create_dir_all(backup_dir) {
        eprintln!("[\x1b[31mFAIL\x1b[0m] Failed to create backup directory: {}", e);
        std::process::exit(1);
    }

    println!("Starting in-memory encrypted backup...");

    // 2. Spawn 'tar' to stream output to stdout instead of a file (-czf -)
    let mut tar_cmd = Command::new("tar")
        .args(["-czf", "-", "/etc/nginx/nginx.conf"])
        .stdout(Stdio::piped())
        .spawn()
        .expect("Failed to spawn tar command");

    // 3. Take tar's stdout and pipe it directly into 'age'
    let tar_stdout = tar_cmd.stdout.take().expect("Failed to open tar stdout");

    // 4. Spawn 'age' to encrypt the stream and write the final ciphertext to disk
    let age_status = Command::new("age")
        .args(["-r", recipient_pubkey, "-o", &target_file])
        .stdin(tar_stdout) // The magic happens here: plaintext never touches disk
        .status()
        .expect("Failed to spawn age command");

    // 5. Check exit statuses gracefully without panicking
    let tar_status = tar_cmd.wait().expect("Failed to wait on tar");

    if tar_status.success() && age_status.success() {
        println!("[\x1b[32mOK\x1b[0m] Encrypted backup securely saved to {}", target_file);
    } else {
        eprintln!("[\x1b[31mFAIL\x1b[0m] Backup pipeline failed. Tar: {}, Age: {}", tar_status, age_status);
        
        // Clean up any partial encrypted files on failure
        if Path::new(&target_file).exists() {
            let _ = std::fs::remove_file(&target_file);
        }
        std::process::exit(1);
    }
}
