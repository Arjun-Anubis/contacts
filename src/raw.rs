use std::{collections::HashMap, str::FromStr};

#[derive(Debug, Clone)]
pub struct RawProperty {
    pub params: HashMap<String, String>,
    pub value: String
}


pub struct PropertyLine(pub String, pub RawProperty);
impl FromStr for PropertyLine {
    type Err = ();
    fn from_str(contents: &str) -> Result<Self, Self::Err> {
        let (prefix, value )= contents.split_once(':').unwrap();
        let binding: Vec<&str> = prefix.split(";").collect();
        let (name, param_strings)  = match binding.as_slice() {
            [name, param_strings @ .. ] => (name.to_string(), param_strings),
            _ => {panic!("Malformed property")}
        };
        
        let mut params = HashMap::new();
        for param_string in param_strings {
            let (param, value) = param_string.split_once('=').unwrap();
            params.insert(param.to_string(), value.to_string());
        }

        Ok(PropertyLine(name, RawProperty { params, value: value.to_string() }))
        
    }
}