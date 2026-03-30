use std::collections::HashMap;

pub struct FuzzyDatabase {
    index: HashMap<u32, Vec<String>>,
}

impl FuzzyDatabase {
    pub fn new() -> Self {
        Self {
            index: HashMap::new(),
        }
    }

    pub fn load_hash(&mut self, raw_hash: String) {
        if let Some(chunk_str) = raw_hash.split(':').next()
            && let Ok(chunk_size) = chunk_str.parse::<u32>()
        {
            self.index.entry(chunk_size).or_default().push(raw_hash);
        }
    }

    fn compare_ssdeep(_h1: &str, _h2: &str) -> u8 {
        ssdeep::compare(_h1, _h2).expect("Failed to compare hashes")
    }
    pub fn check_similarity(&self, target_hash: &str) -> Option<String> {
        let target_chunk_size = target_hash
            .split(':')
            .next()
            .expect("Failed to get chunk size")
            .parse::<u32>()
            .ok();

        let sizes_to_check = [
            target_chunk_size?,
            (target_chunk_size?).saturating_mul(2),
            target_chunk_size? / 2,
        ];

        for size in sizes_to_check {
            if let Some(bucket) = self.index.get(&size) {
                for known_hash in bucket {
                    let score = Self::compare_ssdeep(target_hash, known_hash);

                    // TODO put magic number in function
                    if score > 85 {
                        return Some(known_hash.clone());
                    }
                }
            }
        }
        None
    }
}
