use std::collections::HashMap;
use std::fs::read_to_string;
use crate::{Contact};
use crate::raw::{PropertyLine, RawProperty};


pub fn parse( contents: String ) -> Vec<Contact> {
    // Unfolding
    let contents = contents
        .replace("\r\n", "\n")
        .replace("\n\t", "")
        .replace("\n ", "");

    let mut contacts: Vec<Contact> = Vec::new();
    let mut properties: HashMap<String, RawProperty> = HashMap::new();

    for line in contents.lines() {
        match line.parse() {
            Ok(
                PropertyLine(name, property)
            ) if name.eq_ignore_ascii_case("END") => {

                properties.insert(name, property);
                let contact: Contact = properties.clone().into();
                if contact.is_valid() { contacts.push(contact); }
                else { eprintln!("Invalid contact"); }
                properties.clear();
            },
            Ok(
                PropertyLine(name,property )
            ) => {
                properties.insert(name.clone(), property);
            },
            Err(e) => { eprintln!("Skipping Malformed Property: {:?}", e); }
        }
    };
    contacts
}

pub fn parse_file( filename: &str ) -> Vec<Contact> {
    parse(
        read_to_string(filename)
        .expect("File not found")
    )
}