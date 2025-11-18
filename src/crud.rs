use crate::{input::get_input, model::Person, storage::save_data};
use anyhow::{Context};
use std::collections::HashMap;


pub fn create_person(people: &mut Vec<Person>) -> anyhow::Result<()> {
    println!("\n-- Create Person --");

    let id_input = get_input("Enter ID (number): ")?;
    let id = id_input.trim().parse::<u32>().context("ID must be a number")?;

    let name = get_input("Enter name: ")?;
    let mut attributes = HashMap::new();

    loop {
        let add = get_input("Add attribute? (y/n): ")?;
        if add.trim() != "y" {
            break;
        }

        let key = get_input("Attribute key: ")?;
        let value = get_input("Attribute value: ")?;

        attributes.insert(key.trim().to_string(), value.trim().to_string());
    }

    people.push(Person { 
        id, 
        name: name.trim().to_string(), 
        attributes });

        save_data(people)?;
        println!("Person created!");
        Ok(())

}

pub fn read_people(people: &Vec<Person>) {
    println!("\n-- Current People --");
    for p in people {
        println!("ID: {}, Name: {}", p.id, p.name);
        for (k, v) in &p.attributes {
            println!("  {}: {}", k, v);
        }
    }
}

pub fn update_person(people: &mut Vec<Person>) -> anyhow::Result<()> {
    println!("\n-- Update Person--");

    let id_input = get_input("Enter ID to update: ")?;
    let id = id_input.trim().parse::<u32>().context("ID must be a number")?;

    if let Some(person) = people.iter_mut().find(|p| p.id == id) {
        println!("\nUpdating person '{}'", person.name);

        println!("\n1. Update name");
        println!("2. Add/Update attribute");
        println!("3. Delete attribute");
        println!("4. Back");

        let choice = get_input("\nChoose operation: ")?;

        match choice.trim() {
            "1" => {
                let new_name = get_input("\nEnter new name: ")?;
                person.name = new_name.trim().to_string();
                println!("Name updated.");
            }
            "2" => {
                let key = get_input("Attribute key: ")?;
                let value = get_input("New value: ")?;
                person
                    .attributes
                    .insert(key.trim().to_string(), value.trim().to_string());
                println!("Attribute added/updated.");
            }
            "3" => {
                let key = get_input("Attribute key to delete: ")?;
                if person.attributes.remove(key.trim()).is_some() {
                    println!("Attribute deleted.");
                } else {
                    println!("Attribute not found.");
                }
            }
            "4" => {
                println!("Returning to main menu.");
                return Ok(());
            }
            _ => println!("Invalid choice."),
        }

        save_data(people)?;
    } else {
        println!("Person not found.");
    }
    Ok(())
}

pub fn delete_person(people: &mut Vec<Person>) -> anyhow::Result<()> {
    println!("\n-- Delete Person --");

    let id_input = get_input("Enter ID to delete: ")?;
    let id = id_input.trim().parse::<u32>().context("ID must be a number")?;

    let before = people.len();
    people.retain(|p| p.id != id);

    if people.len() < before {
        save_data(people)?;
        println!("Person deleted!");
    } else {
        println!("Person not found.");
    }
    Ok(())
}