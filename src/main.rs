mod task;
use task::Task;
use task::TaskStatus;


fn main() {
    let mut v: Vec<Task> = Vec::new();

    let mut t1: Task = Task::new();
    t1.id = 1;
    t1.title = String::from("Task1");

    v.push(t1);

    dbg!(&v);
}
