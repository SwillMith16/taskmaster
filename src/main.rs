use command_line_parser as parser;

mod task;
use task::Task;
use task::TaskStatus;
use task::TaskList;

use std::fs;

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

        },
        Functions::List => {

        },
        _ => {}
    }


    let mut t1: Task = Task::new();
    if config.function == Functions::Create {
        t1.id = 1;
        t1.title = config.title;
        t1.description = config.description;
        t1.state = TaskStatus::Todo;
    }

    dbg!(&t1);


    let mut list: task::TaskList = task::TaskList {items: vec![], size: 0};
    list.items.push(t1);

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
                    // if next parameter is available, it should be the ID of the task to display. Otherwise, display all (task_id = -1)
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

fn create_task() -> std::io::Result<()>{
    fs::write("tasklist.txt", b"text")?;

    Ok(())
}

fn print_help() {

}