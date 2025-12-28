use std::fs::File;
use serde::{Deserialize, Serialize};
use std::process::exit;
use crate::TODO_LIST_BACKUP_FILE_NAME;

#[derive(Serialize, Deserialize)]
#[derive(Default)]
pub struct List {

    // pub name: String,
    pub all_tasks: Vec<Task>,
}


#[derive(Serialize, Deserialize)]
#[derive(Default)]
pub struct Task {
    pub task_name: String,
    pub is_completed: bool,
}

impl List {
    pub fn print_all_tasks(&self) {
        let mut counter = 1;
        // let size_spacing = &self.all_tasks.len();
        for task in &self.all_tasks {

            println!("{} {} | {}", counter, task.task_name, if task.is_completed {"complete"} else { "incomplete" });
            counter += 1;
        }
    }
    pub fn add_task(&mut self, slice: &[String]){
        self.save_to_file(TODO_LIST_BACKUP_FILE_NAME);
        for new_task in slice {
            self.all_tasks.push(Task{task_name: new_task.to_string(), is_completed: false});
        }
    }
    pub fn edit_task(&mut self, position: &usize, new_task_name: &String){
        self.save_to_file(TODO_LIST_BACKUP_FILE_NAME);
        self.check_position(position);
        if new_task_name.is_empty() {
            println!("Task name is empty");
            exit(-1);
        }

        self.all_tasks[*position].task_name = new_task_name.clone();

    }

    pub fn sort_tasks(&mut self){
        self.save_to_file(TODO_LIST_BACKUP_FILE_NAME);
        self.all_tasks.sort_by(|a,b| a.is_completed.cmp(&b.is_completed)
            .then(a.task_name.cmp(&b.task_name)));
    }

    pub fn done_task(&mut self, position_list: &Vec<usize>){
        self.save_to_file(TODO_LIST_BACKUP_FILE_NAME);

        for position in position_list {
            self.check_position(position);
            self.all_tasks[*position].is_completed = true;
        }
    }

    pub fn remove_task(&mut self, position: usize){
        self.check_position(&position);
        self.all_tasks.remove(position);
    }

    pub fn reset_all_tasks(&mut self) {
        self.save_to_file(TODO_LIST_BACKUP_FILE_NAME);
        self.all_tasks.clear();
    }

    pub fn save_to_file(&self, filename: &str) {
        let _ = serde_json::to_writer_pretty(&File::create(filename).unwrap(), &self);
    }

    fn check_position(&self, pos: &usize){
        if pos >= &self.all_tasks.len()  {
            println!("Task index out of bounds");
            exit(-1);
        }
    }
}