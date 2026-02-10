use clap::Parser; // This helps us read command-line arguments (like --add, --list, etc.)
use pickledb::{PickleDb, PickleDbDumpPolicy, SerializationMethod}; // This is our database library - it saves our tasks to a file
use std::error::Error; // Standard error handling stuff
use std::path::Path; // Helps us check if files exist

/// This struct defines what commands the user can type in the terminal
/// It's like a menu of options for our app
#[derive(Parser)] // This magic line makes clap automatically parse command-line arguments for us
struct UserArgs {
    /// Add a new task to your TODO list
    /// Usage: cargo run -- --add "1:Buy groceries"
    /// The 'short' means you can use -a instead of --add
    #[clap(short, long, value_parser)]
    add: Option<String>, // Option means this is optional - user might not provide it

    /// Mark a task on your TODO list as completed (removes it from the list)
    /// Usage: cargo run -- --done 1
    #[clap(short, long, value_parser)]
    done: Option<usize>, // usize is just a positive number (like 1, 2, 3...)

    /// List all of your incomplete tasks
    /// Usage: cargo run -- --list
    #[clap(short, long, value_parser)]
    list: bool, // bool means true or false - either they want to list or they don't
}

// This is where our program starts!
// The -> Result<(), Box<dyn Error>> part means "this function might fail, and if it does, it'll tell you why"
fn main() -> Result<(), Box<dyn Error>> {
    // Parse the command-line arguments the user typed
    let u_arg = UserArgs::parse();

    // This is the name of our database file - it'll be created in the same folder as the program
    let database_name = "cli_task.db";

    // Now we check what the user wants to do
    // Think of this like a big "if-else" chain

    if let Some(task_to_add) = u_arg.add {
        // User wants to add a task! Call the add_task function
        add_task(database_name, &task_to_add)?;
    } else if let Some(done_id) = u_arg.done {
        // User wants to mark a task as done! Call the task_done function
        task_done(database_name, done_id)?;
    } else if u_arg.list {
        // User wants to see all their tasks! Call the list_all_tasks function
        list_all_tasks(database_name)?;
    }
    // If none of the above, the program just exits without doing anything

    Ok(()) // Everything went well! Return success
}
// This function adds a new task to our database
// db_name: the name of our database file
// new_task: the task the user wants to add (should be in format "id:task description")
fn add_task(db_name: &str, new_task: &String) -> Result<(), Box<dyn Error>> {
    // First, we need to open our database (or create it if it doesn't exist yet)
    let mut db = if db_exists(db_name) {
        // Database already exists! Let's load it
        // AutoDump means it saves automatically after every change (so we don't lose data)
        // Json means it stores data in JSON format (human-readable)
        PickleDb::load(
            db_name,
            PickleDbDumpPolicy::AutoDump,
            SerializationMethod::Json,
        )?
    } else {
        // Database doesn't exist yet! Let's create a new one
        PickleDb::new(
            db_name,
            PickleDbDumpPolicy::AutoDump,
            SerializationMethod::Json,
        )
    };

    // Now we need to split the user's input into two parts: the ID and the task description
    // Example: "1:Buy groceries" becomes ["1", "Buy groceries"]
    let data = new_task.split(":").collect::<Vec<&str>>();

    // Check if the user gave us the right format (id:description)
    if data.len() == 2 {
        // Perfect! We have both parts. Let's save it to the database
        // data[0] is the ID (like "1")
        // data[1] is the task description (like "Buy groceries")
        db.set(data[0], &data[1].to_string())?;

        // Let's confirm to the user that we saved their task
        println!(
            "The value of id: {} is: {}",
            data[0],
            db.get::<String>(data[0]).unwrap()
        );
    } else {
        // Oops! The user didn't use the right format. Let's tell them how to fix it
        println!("Data should be in 'id:value' format");
        println!("Example: cargo run -- --add \"1:Buy groceries\"");
    }
    Ok(()) // All done!
}
// This function removes a task from the database (because you completed it - nice job!)
// db_name: the name of our database file
// old_task: the ID of the task you want to remove (like 1, 2, 3...)
fn task_done(db_name: &str, old_task: usize) -> Result<(), Box<dyn Error>> {
    // First, check if the database even exists
    if db_exists(db_name) {
        // Cool, it exists! Let's load it
        let mut db = PickleDb::load(
            db_name,
            PickleDbDumpPolicy::AutoDump,
            SerializationMethod::Json,
        )?;

        // Try to remove the task with the given ID
        // We need to convert the number to a string because our database stores IDs as strings
        let success = db.rem(&old_task.to_string())?;

        // Check if the removal worked
        if success {
            println!("Task is marked done successfully");
            println!("Great job completing that task! 🎉");
        } else {
            // The task ID wasn't found in the database
            println!("Task is not found");
            println!("Make sure you're using the right task ID. Run --list to see all tasks.");
        }
    } else {
        // Uh oh, the database doesn't exist yet (user hasn't added any tasks)
        println!("Database doesn't exist");
        println!("You need to add some tasks first before you can mark them as done!");
    };
    Ok(()) // All done!
}
// This function shows all the tasks you have in your TODO list
// db_name: the name of our database file
fn list_all_tasks(db_name: &str) -> Result<(), Box<dyn Error>> {
    // First, check if the database exists
    if db_exists(db_name) {
        // Great! Let's load it (we don't need 'mut' here because we're only reading, not changing anything)
        let db = PickleDb::load(
            db_name,
            PickleDbDumpPolicy::AutoDump,
            SerializationMethod::Json,
        )?;

        println!("You have the following tasks: ");

        // Loop through all the tasks in the database
        // kv stands for "key-value" - each task has an ID (key) and description (value)
        for kv in db.iter() {
            // Print each task in format: "1. Buy groceries"
            println!("{}. {}", kv.get_key(), kv.get_value::<String>().unwrap());
        }
    } else {
        // Database doesn't exist yet - user hasn't added any tasks
        println!("Database doesn't exist");
        println!(
            "You don't have any tasks yet. Add one with: cargo run -- --add \"1:Your task here\""
        );
    };
    Ok(()) // All done!
}

// This is a helper function that checks if our database file exists
// db_name: the name of the file we're looking for
// Returns: true if the file exists, false if it doesn't
fn db_exists(db_name: &str) -> bool {
    Path::new(db_name).exists() // Simple one-liner that does all the work!
}
