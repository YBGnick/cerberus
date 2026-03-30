enum OS {
    Linux,
    Windows,
}

#[derive(Debug, Clone)]
pub struct NormalizedEvent {
    pub os: OS,
    pub event_type: String,
    pub pid: u32,
    pub parent_pid: u32,
    pub executable_path: String,
    pub command_line: String,
}
