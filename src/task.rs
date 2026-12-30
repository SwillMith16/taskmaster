#[derive(Debug)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Complete,
}

#[derive(Debug)]
pub struct Task {
    pub id: u32,
    pub title: String,
    pub description: String,
    pub state: TaskStatus
}

impl Task {
    pub fn new() -> Self {
        Task {
            id: 0,
            title: String::from(""),
            description: String::from(""),
            state: TaskStatus::Todo
        }
    }
}