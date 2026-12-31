use command_line_parser as parser;

mod task;
use task::Task;
use task::TaskStatus;
use task::TaskList;

use std::fs;
use serde_json;

#[derive(Debug, PartialEq)]
enum Functions {
    Create,
    Progress,
    Complete,
    Update,
    Delete,
    List,
    Clear
}

#[derive(Debug)]
struct Config {
    function: Functions,
    task_id: i32,
    title: String,
    description: String,
}


fn main() {
    let args: parser::Args = parser::parse_args();

    let config: Config = create_config(&args).expect("Failed to create config");

    match config.function {
        Functions::Create => {
            create_task(&config).expect("Failed to create task");
        },
        Functions::List => {
            list_tasks(&config.task_id);
        },
        _ => {}
    }

}

fn create_config(args: &parser::Args) -> Result<Config, String> {

    // default config
    let mut config: Config = Config {
        function: Functions::List,
        task_id: -1,
        title: String::from("New task"),
        description: String::from(""),
    };

    let mut param_it = args.params.iter();

    // iterate through the parameters
    while let Some(param) = param_it.next() {
        match param.as_str() {
            "list" => {
                config.function = Functions::List;
                match param_it.next() {
                    // if next parameter is available, it should be the ID of the task to display
                    Some(param) => {
                        let task_id_str = String::from(param);
                        let task_id = task_id_str.parse::<i32>();
                        match task_id {
                            Ok(task_id) => config.task_id = task_id,
                            Err(_) => return Err(format!("'list' target only accepts 1 integer parameter as the ID of the task to display"))
                        }
                        break;
                    }
                    None => {
                        config.task_id = -1;
                        break;
                    }
                }
            },
            "create" => {
                config.function = Functions::Create;
                let options: &Vec<(String, String)> = &args.options;
                for opt in options {
                    let (opt, setting) = opt;
                    match opt.as_str() {
                        "title" | "t" => {
                            config.title = setting.clone();
                        },
                        "description" | "d" => {
                            config.description = setting.clone();
                        },
                        other => {return Err(format!("Unknown option ('{other}') specified for target 'create'"))}
                    }
                }
                break;
            },
            other => {
                return Err(format!("Unknown target '{other}'"));
            }
        }
    }
    
    Ok(config)

}

fn create_task(config: &Config) -> std::io::Result<()> {

    // if tasklist file doesn't exist, create it
    let filename = "tasklist.json";
    if !fs::exists(filename)? {
        fs::write(filename, "{}").expect(format!("Failed to create {}", filename).as_str());
    }

    // read from tasklist file and convert to TaskList object
    let data = fs::read_to_string(filename);
    let mut task_list: TaskList = serde_json::from_str(data.unwrap().as_str())?;

    // Create a new task and put it in the tasklist
    let new_task: Task = Task {
        id: task_list.next_id,
        title: config.title.clone(),
        description: config.description.clone(),
        state: TaskStatus::Todo
    };
    task_list.items.push(new_task);
    task_list.next_id = task_list.next_id + 1;

    // Convert TaskList back to json string and write back to tasklist file
    let new_task_list_str = serde_json::to_string_pretty(&task_list)?;
    fs::write(filename, new_task_list_str).expect(format!("Failed to write to {}", filename).as_str());

    Ok(())
}

fn list_tasks(task_id: &i32) {
    // if tasklist file doesn't exist, error
    let filename = "tasklist.json";
    fs::exists(filename).expect(format!("Tasklist file ({}) does not exist or cannot be opened", filename).as_str());

    // read from tasklist file and convert to TaskList object
    let data = fs::read_to_string(filename);
    let mut task_list: TaskList = serde_json::from_str(data.unwrap().as_str()).expect("Failed to construct TaskList from tasklist json data");

    if *task_id >= 0 {
        let task_id = *task_id as u32;
        for task in task_list.items {
            if task.id == task_id {
                task.display();
                return;
            }
        }
        println!("<NOT FOUND>\nTask id ({}) not found in task list", task_id);
    }
    else {
        // list all tasks
    }
}

fn print_help() {

}