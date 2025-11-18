use crate::{input::get_input, model::Person};
use anyhow;

pub fn search_people(people: &Vec<Person>) -> anyhow::Result<()> {
    println!("\n-- Search People --");
    println!("1. Search by name");
    println!("2. Search by attribute");
    println!("3. Back");

    let choice = get_input("\nEnter choice: ")?;

    match choice.trim() {
        "1" => Ok(search_by_name(people)?),
        "2" => Ok(search_by_attribute(people)?),
        "3" => {
            println!("\nReturning to main menu.");
            Ok(())
        },
        _ => {
            println!("\nInvalid choice.");
            Ok(())
        }
    }
}

pub fn search_by_name(people: &Vec<Person>) -> anyhow::Result<()> {
    let query = get_input("\nEnter name to search: ")?;
    let query = query.trim().to_lowercase();

    println!("\n-- Search Results --");

    let mut found = false;
    for p in people {
        if p.name.to_lowercase().contains(&query) {
            println!("\nID: {}, Name: {}", p.id, p.name);
            for (k, v) in &p.attributes {
                println!("  {}: {}", k, v);
            }
            found = true;
        }
    }

    if !found {
        println!("\nNo matching people found.");
    }
    Ok(())
}

pub fn search_by_attribute(people: &Vec<Person>) -> anyhow::Result<()> {
    let key = get_input("Enter attribute key (or leave blank): ")?;
    let value = get_input("Enter attribute value (or leave blank): ")?;

    let key = key.trim().to_lowercase();
    let value = value.trim().to_lowercase();

    println!("\n-- Search Results --");

    let mut found = false;

    for p in people {
        for (k, v) in &p.attributes {
            let key_match = key.is_empty() || k.to_lowercase().contains(&key);
            let value_match = value.is_empty() || v.to_lowercase().contains(&value);

            if key_match && value_match {
                println!("ID: {}, Name: {}", p.id, p.name);
                for (k2, v2) in &p.attributes {
                    println!("  {}: {}", k2, v2);
                }
                found = true;
                break;
            }
        }
    }
    if !found {
        println!("\nNo matching people found.");
    }
    Ok(())
}