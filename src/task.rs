use serde::{Deserialize, Serialize};

#[derive(Debug, PartialEq, Eq, PartialOrd, Ord, Copy, Clone, Serialize, Deserialize)]
pub enum TaskStatus {
    Todo,
    InProgress,
    Complete,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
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

    pub fn display(mut self) {
        if self.description == "".to_string() {
            self.description = "<no description>".to_string();
        }
        println!("{}: {}\n{:?}\n\n{}", self.id, self.title, self.state, self.description);
    }
}

#[derive(Debug, Serialize, Deserialize)]
pub struct TaskList {
    pub items: Vec<Task>,
    pub next_id: u32,
}

impl TaskList {
    pub fn display_all(self) {
        let mut sorted_items = self.items.clone();
        sorted_items.sort_by_key(|task| (task.state, task.id));

        let mut it = sorted_items.iter();

        let mut current_state: TaskStatus = TaskStatus::Todo;
        let mut first_task: bool = true;

        println!("Total tasks: {}", self.items.len());

        loop {
            let mut completion_mark = ' ';
            match it.next() {
                Some(task) => {
                    if task.state == TaskStatus::Complete { completion_mark = 'x'; };
                    if task.state == current_state {
                        if first_task {
                            println!("{:?}:", task.state);
                            first_task = false;
                        }
                        println!("   [{}] {} - {}", completion_mark, task.id, task.title);
                    }
                    else {
                        current_state = task.state;
                        println!("{:?}:", task.state);
                        println!("   [{}] {} - {}", completion_mark, task.id, task.title);
                    }
                    
                }
                None => { break; }
            }
        }
    }
}