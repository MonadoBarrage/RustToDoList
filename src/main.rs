// use std::collections::HashMap;
use std::env;
use std::fs::{read_to_string};
use std::process::exit;
use serde_json;

use crate::todo_list::List;
pub mod todo_list;

const TODO_LIST_FILE_NAME: &str = "mylist.json";
const TODO_LIST_BACKUP_FILE_NAME: &str = "backup.json";

fn main() {


    let mut new_list = read_file(&TODO_LIST_FILE_NAME);


    let args : Vec<String> = env::args().collect();
    parse_arguments_and_run(args, &mut new_list, &TODO_LIST_FILE_NAME);
}

fn parse_arguments_and_run(args: Vec<String>, list: &mut List, filename: &str) {
    if args.len() < 2 {
        println!("Too few arguments provided");
        exit(-1);
    }
    if args[1] == "add" {
        if args.len() < 3 {
            println!("Add: Not enough arguments provided");
            exit(-1);
        }
        list.add_task(&args[2..]);
    }

    else if args[1] == "edit" {
        if args.len() < 4 {
            println!("Edit: Not enough arguments provided");
            exit(-1);
        }
        let position = args[2].parse::<usize>().expect("Invalid argument position") - 1;

        list.edit_task(&position, &args[3]);
    }

    else if args[1] == "done" {
        if args.len() < 3 {
            println!("Done: Not enough arguments provided");
            exit(-1);
        }

        let position_list: Vec<usize> = args[2..]
            .iter()
            .map(|x| x.parse::<usize>().expect("Invalid argument position")-1).collect();

        list.done_task(&position_list);

    }

    else if args[1] == "rm" {
        if args.len() < 3 {
            println!("Remove: Not enough arguments provided");
            exit(-1);
        }
        let position = args[2].parse::<usize>().expect("Invalid argument position") - 1;

        list.remove_task(position);
    }
    else if args[1] == "reset" {
        list.reset_all_tasks();
    }
    else if args[1] == "restore" {
        restore_from_backup(TODO_LIST_FILE_NAME, TODO_LIST_BACKUP_FILE_NAME);
        exit(1);
    }
    else if args[1] == "sort" {
        list.sort_tasks();

    }

    else if args[1] == "list" {
        list.print_all_tasks();
    }
    else{
        println!("Invalid arguments provided");
        exit(-1);
    }
    list.save_to_file(filename);
}

fn read_file(filename: &str) -> List{
    let file = read_to_string(&filename);
    if file.is_err() {
        return List::default();
    }
    let new_json: List = serde_json::from_str(&file.unwrap().as_str()).unwrap_or_default();
    new_json
}

fn restore_from_backup(filename_to_replace: &str, filename_backup: &str)  {
    let backup_info = read_file(&filename_backup);
    backup_info.save_to_file(filename_to_replace);
}