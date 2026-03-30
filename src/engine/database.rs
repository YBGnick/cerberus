use std::io::{self, BufRead, ErrorKind};
use std::{fs::File, path::Path};

use bloomfilter::Bloom;

pub struct ThreatDatabase {
    filter: Bloom<String>,
}

impl ThreatDatabase {
    pub fn new(capacity: usize, false_positive_rate: f64) -> Self {
        let filter = Bloom::new_for_fp_rate(capacity, false_positive_rate)
            .expect("Failed to create Bloom filter");
        Self { filter }
    }

    pub fn load_from_file(&mut self, filepath: &str) -> io::Result<()> {
        let path = Path::new(filepath);
        let file = match File::open(path) {
            Ok(f) => f,
            Err(e) => {
                eprintln!("failed to open file");
                return std::error::Error(ErrorKind::NotFound);
            }
        };
        let reader = io::BufReader::new(file);

        let mut count = 0;
        reader
            .lines()
            .map_while(Result::ok)
            .filter(|hash| !hash.starts_with('#') && !hash.is_empty())
            .for_each(|hash| {
                self.filter.set(&hash);
                count += 1;
            });

        Ok(())
    }

    pub fn check_hash(&self, target_hash: &str) -> bool {
        self.filter.check(&target_hash.to_string())
    }
}
