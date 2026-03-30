use std::{fs, io::Cursor};

use zip::ZipArchive;

pub fn update_sigma_rules(output_dir: &str) -> Result<(), Box<dyn std::error::Error>> {
    let target_url = "https://github.com/SigmaHQ/sigma/archive/refs/heads/master.zip";
    let response = reqwest::blocking::get(target_url).expect("Failed to update sigma rules");

    if !response.status().is_success() {
        return Err("Failed to download rules from github".into());
    }

    let bytes = response
        .bytes()
        .expect("Failed to update sigma rules: reading zip");
    let reader = Cursor::new(bytes);

    let mut archive = ZipArchive::new(reader).expect("Failed to open zip file");

    fs::create_dir_all(output_dir);

    for i in 0..archive.len() {
        let mut file = archive.by_index(i)?;
        let outpath = match file.enclosed_name() {
            Some(path) => path.to_owned(),
            None => continue,
        };

        let path_str = outpath.to_string_lossy();
        if path_str.starts_with("sigma-master/rules/") && path_str.ends_with(".yml") {
            let clean_name = Path::new(&path_str).file_name().unwrap();
            let final_path = Path::new(output_dir).join(clean_name);

            if let Some(p) = final_path.parent() {
                if !p.exists() {
                    fs::create_dir_all(p).expect("Failed to create directory");
                }
            }
        }
    }

    Ok(())
}
