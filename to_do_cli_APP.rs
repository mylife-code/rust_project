use std::fs::{self, OpenOptions} ;
use std::io::{self, Write} ;

struct Task {
    title: String,
    completed: bool,
}

fn main() {
    println!("Simple To-Do List App") ;
    println!("-----------------------") ;

    let mut todos: Vec<Task> = load_tasks() ;
    loop {
        println!("\nEnter : 1 -> to add task ") ;
        println!("Enter : 2 -> to see all tasks") ;
        // println!("Enter : 3 -> to delete task") ;
        println!("Enter : 3 -> to mark task completed") ;
        println!("Enter : 4 -> to close the program") ;


        let mut choice = String::new() ;
        io::stdin().read_line(&mut choice).unwrap() ;
        match choice.trim() {
            "1" => add_task(&mut todos) ,
            "2" => view_task(&todos) ,
            // "3" => remove_task(&mut todos) ,
            "3" => complete_task(&mut todos) ,
            "4" => {
                println!("The program is closeing...-> Bye") ;
                break ;
            }
            _ => println!("Invalid input! Plz Enter 1-4 : ") ,
        }
    }
}

fn add_task(todos: &mut Vec<Task>) {
    println!("Enter New task here : ") ;
    let mut task = String::new() ;
    io::stdin().read_line(&mut task).unwrap() ;
    let task =  task.trim() ;

    if task.is_empty() {
        println!("The task is doesn't be empty!") ;
       return ;
    }

    todos.push(Task {
        title: task.to_string(),
        completed: false,
    });

    save_tasks(todos);
    println!("Task added succesfully!") ;
}

fn view_task(todos: &Vec<Task>) {
    if todos.is_empty() {
        println!("There is no task!");
        return;
    }
    println!("\nAll Task...") ;
    for (i, task) in todos.iter().enumerate() {
        let status = if task.completed {"yes"} else {"no"} ;
        println!("{}. {} [{}]", i + 1, task.title, status) ;
    }
}

fn complete_task(todos: &mut Vec<Task>) {
    if todos.is_empty() {
        println!("No tasks available") ;
        return ;
    }

    view_task(todos) ;
    println!("Enter task number to mark complete") ;

    let mut input = String::new() ;
    io::stdin().read_line(&mut input).unwrap() ;

    let index: usize = match input.trim().parse() {
        Ok(num) => num,
        Err(_) => {
            println!("Enter valid number!") ;
            return ;
        }
    };

    if index == 0 || index > todos.len() {
        println!("Invalid number!") ;
        return ;
    }

    todos[index - 1].completed = true ;
    save_tasks(todos) ;
    println!("Task marked as completed!") ;
}

fn save_tasks(todos: &Vec<Task>) {
    let mut file = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open("tasks.txt")
        .unwrap() ;

    for task in todos {
        let line = format!("{}, {}\n", task.completed, task.title) ;
        file.write_all(line.as_bytes()).unwrap() ;
    }
}

fn load_tasks() -> Vec<Task> {
    let content = fs::read_to_string("tasks.txt") ;
    let mut todos = Vec::new() ;

    if let Ok(data) = content {
        for line in data.lines() {
            let parts: Vec<&str> = line.splitn(2, ',').collect() ;
            if parts.len() == 2 {
                let completed = parts[0].parse().unwrap_or(false) ;
                let title = parts[1].to_string() ;

                todos.push(Task {title, completed}) ;
            }
        }
    }
    todos
}
