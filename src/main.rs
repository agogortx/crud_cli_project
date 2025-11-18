mod crud;
mod input;
mod model;
mod search;
mod storage;

use anyhow::{Context, Result};

use crate::{crud::{create_person, delete_person, read_people, update_person}, input::get_input, search::search_people};

fn main() -> Result<()> {
    let mut people = storage::load_data().context("Failed to load JSON file")?;

    loop {
        println!("\n=== CRUD menu ===");
        println!("1. Create Person");
        println!("2. Read People");
        println!("3. Update Person");
        println!("4. Delete Person");
        println!("5. Search");
        println!("6. Exit");

    let choice = get_input("\nEnter choice: ")?;

    match choice.trim() {
        "1" => create_person(&mut people)?,
        "2" => read_people(&people),
        "3" => update_person(&mut people)?,
        "4" => delete_person(&mut people)?,
        "5" => search_people(&people)?,
        "6" => {
            println!("Goodbye!");
            break;
        }
        _ => println!("Invalid choice."),
    }
}
    Ok(())
}