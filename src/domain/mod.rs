pub mod task_lifecycle;

#[allow(dead_code)]
pub const TASK_PIPELINE_STAGES: [&str; 6] = [
    "planning",
    "development",
    "review",
    "qa testing",
    "fix loops",
    "pr preparation",
];
