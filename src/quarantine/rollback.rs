use std::fs;
use std::path::Path;

pub struct RollbackManager {
    cache_dir: String,
}

impl RollbackManager {
    pub fn backup_before_write(&self, target_file: &str, acting_pid: u32) {
        let file_name = Path::new(target_file).file_name().unwrap();

        let pid_cache_dir = format!("{}/pid_{}", self.cache_dir, acting_pid);
        fs::create_dir_all(&pid_cache_dir).unwrap();

        let backup_path = format!("{}/{}", pid_cache_dir, file_name.to_string_lossy());

        let _ = fs::copy(target_file, backup_path);
    }

    pub fn execute_rollback(&self, malicious_pid: u32) {
        let pid_cache_dir = format!("{}/pid_{}", self.cache_dir, malicious_pid);
        let dir_path = Path::new(&pid_cache_dir);

        if !dir_path.exists() {
            return;
        }

        println!(
            "⏪ Initiating Auto-Rollback for damage caused by PID {}...",
            malicious_pid
        );

        for entry in fs::read_dir(dir_path).unwrap() {
            let entry = entry.unwrap();

            let original_target = format!(
                "C:/Users/Target/Documents/{}",
                entry.file_name().to_string_lossy()
            );

            fs::copy(entry.path(), original_target).unwrap();
            println!("   [+] Restored {}", entry.file_name().to_string_lossy());
        }

        fs::remove_dir_all(dir_path).unwrap();
        println!("✅ Rollback complete. Data restored.");
    }
}
