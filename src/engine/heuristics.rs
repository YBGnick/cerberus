use std::error::Error;
use std::fs;

use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct BehavioralRule {
    pub id: String,
    pub title: String,
    pub threat_level: u32,
    pub target_event: String,
    pub selection: SelectionCriteria,
}

#[derive(Debug, Deserialize)]
pub struct SelectionCriteria {
    pub parent_image: Option<Vec<String>>,
    pub child_image: Option<Vec<String>>,
    pub command_line_contains: Option<Vec<String>>,
}

pub struct HeuristicEngine {
    rules: Vec<BehavioralRule>,
}

impl HeuristicEngine {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn load_rules(&mut self, directory: &str) -> Result<(), Box<dyn Error>> {
        for entry in fs::read_dir(directory).expect("failed to read directory") {
            let entry = entry.expect("failed to read entry");
            if entry.path().extension().and_then(|s| s.to_str()) == Some("yaml") {
                let file_contents = fs::read_to_string(entry.path()).expect("failed to read entry");
                let rule: BehavioralRule = match serde_yaml2::from_str(&file_contents) {
                    Ok(f) => f,
                    Err(e) => {
                        eprintln!("failed to parse yaml: {}", e);
                        continue;
                    }
                };
                self.rules.push(rule);
            }
        }
        Ok(())
    }

    pub fn evaluate_process_create(
        &self,
        parent_name: &str,
        child_name: &str,
        cmd_line: &str,
    ) -> u32 {
        let mut total_score = 0;
        let parent_lower = parent_name.to_lowercase();
        let child_lower = child_name.to_lowercase();
        let cmd_lower = cmd_line.to_lowercase();

        for rule in &self.rules {
            if rule.target_event != "ProcessCreate" {
                continue;
            }

            let mut matches = true;

            if let Some(parents) = &rule.selection.parent_image {
                if !parents
                    .iter()
                    .any(|p| parent_lower.contains(&p.to_lowercase()))
                {
                    matches = false;
                }
            }

            if matches {
                if let Some(children) = &rule.selection.child_image {
                    if !children
                        .iter()
                        .any(|c| child_lower.contains(&c.to_lowercase()))
                    {
                        matches = false;
                    }
                }
            }

            if matches {
                if let Some(args) = &rule.selection.command_line_contains {
                    if !args
                        .iter()
                        .any(|arg| cmd_lower.contains(&arg.to_lowercase()))
                    {
                        matches = false;
                    }
                }
            }

            if matches {
                println!("{} (+{} threat score)", rule.title, rule.threat_level);
                total_score += rule.threat_level;
            }
        }

        total_score
    }
}
