mod task;
use task::Task;
use task::TaskStatus;


fn main() {
    let mut t1: Task = Task::new();
    t1.id = 1;
    t1.title = String::from("Task1");
    t1.state = TaskStatus::Todo;

    let mut t2: Task = Task::new();
    t2.id = 2;
    t2.title = String::from("Task2");
    t2.state = TaskStatus::Complete;

    let mut t3: Task = Task::new();
    t3.id = 3;
    t3.title = String::from("Task3");
    t3.state = TaskStatus::Todo;

    let mut list: task::TaskList = task::TaskList {items: vec![], size: 0};
    list.items.push(t1);
    list.items.push(t2);
    list.items.push(t3);


    // dbg!(&list);

    list.display_all();
}

