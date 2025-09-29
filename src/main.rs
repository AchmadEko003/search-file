use std::{io::stdin};

struct FileInfo {
    path: String,
    is_directory: bool,
    is_file: bool,
    size: u64,
}

fn main() {
    let mut file_name = String::new();
    let mut current_path = std::path::PathBuf::new();
    
    stdin().read_line(&mut file_name).expect("Failed to read line");

    current_path = match std::env::current_dir() {
        Ok(path) => path,
        Err(e) => {
            eprintln!("Error getting current directory: {}", e);
            return;
        }
    };

    let output = std::process::Command::new(check_locate_linux())
        .arg("-i")
        .arg(file_name.trim())
        .current_dir(current_path)
        .output()
        .expect("Failed to execute command");

    let stdout = String::from_utf8_lossy(&output.stdout);

    for item in stdout.lines() {
        let path = std::path::Path::new(item);

        match std::fs::metadata(path) {
            Ok(meta) => {
                let convert_result = FileInfo {
                    path: path.to_str().unwrap().to_string(),
                    is_directory: meta.is_dir(),
                    is_file: meta.is_file(),
                    size: meta.len(),
                };

                println!(
                    "{} | {} | {} | {}",
                    convert_result.path,
                    convert_result.is_directory,
                    convert_result.is_file,
                    convert_result.size
                )
            }
            Err(e) => {
                eprintln!("Error reading metadata for {}: {}", path.display(), e);
            }
        }
    }
}

fn check_locate_linux() -> String {
    let base_path: String = String::from("/var/lib/");

    let mut file_to_read = String::new();

    match std::fs::exists(base_path + "plocate") {
        Ok(true) => file_to_read = "plocate".into(),
        Ok(false) => file_to_read = "mlocate".into(),
        Err(e) => {
            eprintln!("Error checking for plocate: {}", e);
        }
    }

    file_to_read
}
