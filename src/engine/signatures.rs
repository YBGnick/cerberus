use memmap2::MmapOptions;
use std::{
    fmt::Error,
    fs::{self, File},
};
use yara_x::{Compiler, Scanner};

use crate::engine::{database::ThreatDatabase, fuzzy::FuzzyDatabase};

fn calculate_entropy(data: &[u8]) -> f64 {
    if data.is_empty() {
        return 0.0;
    }

    let mut byte_counts = [0usize; 256];
    for &byte in data {
        byte_counts[byte as usize] += 1;
    }

    let mut entropy = 0.0f64;
    let data_len = data.len() as f64;

    for &count in &byte_counts {
        if count > 0 {
            let probability = count as f64 / data_len;
            entropy -= probability * probability.log2();
        }
    }

    entropy
}
pub fn scan_with_yara(file_path: &str) -> Result<bool, yara_x::ScanError> {
    let rule_string = r#"

    "#;

    let mut compiler = Compiler::new();
    let _ = compiler.add_source(rule_string);
    let rules = compiler.build();
    let file = match File::open(file_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("failed to open file");
            return Error(e);
        }
    };

    // TODO make sure it doesn't panic
    let mmap = unsafe { MmapOptions::new().map(&file).expect("Could not read file") };

    let mut scanner = Scanner::new(&rules);
    let scanner_results = scanner.scan(&mmap).expect("Failed to scan file");

    let matching_rules: Vec<_> = scanner_results.matching_rules().collect();

    if matching_rules.is_empty() {
        // NO Threat detected
        Ok(false)
    } else {
        // Yes Threat detected
        Ok(true)
    }
}

pub fn entropy_analysis(file_path: &str) -> Result<f64, Error> {
    let file = match File::open(file_path) {
        Ok(f) => f,
        Err(e) => {
            eprintln!("failed to open file");
            return Error(e);
        }
    };

    let mmap = unsafe { MmapOptions::new().map(&file).expect("could not read file") };

    let score = calculate_entropy(&mmap);

    Ok(score)
}

pub fn verify_hash_on_disc(database: &ThreatDatabase, fuzzy: &FuzzyDatabase, _hash: &str) -> bool {
    let hash = fuzzy
        .check_similarity(_hash)
        .expect("Failed to check similarity");
    database.check_hash(&hash)
}
