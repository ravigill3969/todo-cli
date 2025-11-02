use std::fmt;
use std::fs::File;
use std::io::{self, Read, Write};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};

enum AppError {
    Io(std::io::Error),
    EmptyInput,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Todo {
    pub id: usize,
    pub title: String,
    pub done: bool,
}

static TODO_STORE: Mutex<Vec<Todo>> = Mutex::new(Vec::new());

impl fmt::Display for AppError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            AppError::Io(e) => write!(f, "IO error: {}", e),
            AppError::EmptyInput => write!(f, "Input cannot be empty"),
        }
    }
}

impl From<std::io::Error> for AppError {
    fn from(e: std::io::Error) -> Self {
        AppError::Io(e)
    }
}

fn main() {
    let mut file_content = String::new();
    match File::open("./todo/todo.json") {
        Err(e) => {
            println!("Error opening file: {}", e);
            create_file();
        }
        Ok(mut file) => {
            if let Err(err) = file.read_to_string(&mut file_content) {
                eprintln!("Error reading file: {}", err);
            } else if !file_content.is_empty() {
                if let Ok(todos) = serde_json::from_str::<Vec<Todo>>(&file_content) {
                    let mut store = TODO_STORE.lock().unwrap();
                    *store = todos;
                    println!("Loaded todos from file.");
                } else {
                    println!("Error parsing JSON, starting fresh.");
                }
            }
        }
    }

    loop {
        println!("Enter (a) if you want to add another todo");
        println!("Enter (r) if you want to remove a todo");
        println!("Enter (g) if you want to get all todo");
        println!("Enter (c) if you want to remove all todo");
        println!("Enter (m) if you want to mark todo as complete");
        println!("Enter (u) if you want to mark todo as uncomplete");
        println!("Enter (rm) if you want to remove todos markes as complete");
        println!("Enter (exit) if you want to exit");
        let input = match read_input("What do you want to do? ") {
            Ok(value) => value,
            Err(e) => {
                eprintln!("Error: {}", e);
                return;
            }
        };

        match input.as_str() {
            "a" => {
                let todo_text = match read_input("Enter a todo: ") {
                    Ok(v) => v,
                    Err(e) => {
                        eprintln!("Error: {}", e);
                        return;
                    }
                };
                let mut store = TODO_STORE.lock().unwrap();
                let id = store.len() + 1;
                let todo = Todo {
                    id,
                    done: false,
                    title: todo_text.to_string(),
                };
                store.push(todo);
                drop(store);
                save_to_file();
            }
            "g" => {
                if TODO_STORE.lock().unwrap().len() == 0 {
                    println!("Todo store is empty!");
                    return;
                }
                let todos = TODO_STORE.lock().unwrap();
                for todo in todos.iter() {
                    println!(
                        "ID: {}, Title: {}, Done: {}",
                        todo.id, todo.title, todo.done
                    );
                }
            }
            "c" => {
                if TODO_STORE.lock().unwrap().len() == 0 {
                    println!("Todo store is empty!");
                    return;
                }
                TODO_STORE.lock().unwrap().clear();
                println!("Store is clear!");
                save_to_file();
            }
            "r" => {
                {
                    let mut todos = TODO_STORE.lock().unwrap();
                    for todo in todos.iter() {
                        println!(
                            "ID: {}, Title: {}, Done: {}",
                            todo.id, todo.title, todo.done
                        );
                    }

                    let id_str = match read_input("Enter the index of todo you want to remove: ") {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            return;
                        }
                    };

                    match id_str.trim().parse::<usize>() {
                        Ok(num) if num > 0 => {
                            for i in 0..todos.len() {
                                if todos[i].id == num {
                                    let removed = todos.remove(i);

                                    println!(
                                        "Todo with id {} and title {} has been removed",
                                        removed.id, removed.title
                                    );
                                }
                            }
                        }
                        _ => println!("Invalid index."),
                    }
                }
                save_to_file();
            }
            "m" => {
                {
                    let mut todos = TODO_STORE.lock().unwrap();
                    for (index, todo) in todos.iter().enumerate() {
                        if todo.done == true {
                            continue;
                        }
                        println!(
                            "Index: {}, ID: {}, Title: {}, Done: {}",
                            index, todo.id, todo.title, todo.done
                        );
                    }

                    let id_str = match read_input("Enter the id of todo you want to mark as done: ")
                    {
                        Ok(v) => v,
                        Err(e) => {
                            eprintln!("Error: {}", e);
                            return;
                        }
                    };

                    match id_str.trim().parse::<usize>() {
                        Ok(num) if num > 0 && num <= todos.len() => {
                            let mut found = false;

                            for todo in todos.iter_mut() {
                                if todo.id == num {
                                    todo.done = true;
                                    println!(
                                        "Todo with id {} and title '{}' has been marked as complete",
                                        todo.id, todo.title
                                    );
                                    found = true;
                                    break;
                                }
                            }

                            if !found {
                                println!("No todo found with ID {}", num);
                            }
                        }

                        Ok(_) => println!("Invalid todo ID (out of range)."),

                        Err(e) => println!("Invalid input (not a number): {}", e),
                    }
                }

                save_to_file();
            }
            "u" => {
                {
                    let mut todos = TODO_STORE.lock().unwrap();
                    for (index, todo) in todos.iter().enumerate() {
                        if todo.done == false {
                            continue;
                        }
                        println!(
                            "Index: {}, ID: {}, Title: {}, Done: {}",
                            index, todo.id, todo.title, todo.done
                        );
                    }

                    let id_str =
                        match read_input("Enter the id of todo you want to mark as incomplete: ") {
                            Ok(v) => v,
                            Err(e) => {
                                eprintln!("Error: {}", e);
                                return;
                            }
                        };

                    match id_str.trim().parse::<usize>() {
                        Ok(num) if num > 0 && num <= todos.len() => {
                            let mut found = false;

                            for todo in todos.iter_mut() {
                                if todo.id == num {
                                    todo.done = false;
                                    println!(
                                        "Todo with id {} and title '{}' has been marked as incomplete",
                                        todo.id, todo.title
                                    );
                                    found = true;
                                    break;
                                }
                            }

                            if !found {
                                println!("No todo found with ID {}", num);
                            }
                        }

                        Ok(_) => println!("Invalid todo ID (out of range)."),

                        Err(e) => println!("Invalid input (not a number): {}", e),
                    }
                }

                save_to_file();
            }
            "rm" => {
                {
                    let mut todos = TODO_STORE.lock().unwrap();
                    let mut total_todos_removed = 0;
                    for i in 0..todos.len() - 1 {
                        if todos[i].done == true {
                            todos.remove(i);
                            total_todos_removed = total_todos_removed + 1;
                        }
                    }

                    println!("Total todos removed {}", total_todos_removed);
                }
                save_to_file();
            }
            "exit" => {
                break;
            }
            _ => println!("Unknown command"),
        }
    }
}

fn read_input(prompt: &str) -> Result<String, AppError> {
    print!("{}:", prompt);
    io::stdout().flush().unwrap();

    let mut input = String::new();
    io::stdin().read_line(&mut input).map_err(AppError::Io)?;

    let trimmed = input.trim();

    if trimmed.is_empty() {
        Err(AppError::EmptyInput)
    } else {
        Ok(trimmed.to_string())
    }
}

fn create_file() {
    match std::fs::create_dir_all("./todo") {
        Err(e) => println!("Error creating dir {}: ", e),
        Ok(_) => println!("Dir created successfully!"),
    }

    match File::create_new("./todo/todo.json") {
        Ok(_) => println!("File created successfully!"),
        Err(e) => {
            println!("Unable to create file: {}", e)
        }
    }
}

fn save_to_file() {
    let todos = TODO_STORE.lock().unwrap();

    match std::fs::File::create("./todo/todo.json") {
        Ok(mut file) => {
            if let Err(e) = serde_json::to_writer_pretty(&mut file, &*todos) {
                eprintln!("Error writing JSON: {}", e);
            } else {
                println!("Saved {} todos to file.", todos.len());
            }
        }
        Err(e) => eprintln!("Error opening file for writing: {}", e),
    }
}
