use std::str::FromStr;
use super::base::*;

macro_rules! composite {
    ($name:ident, $ty:ty $(, $field:ident )* ) => {
        #[derive(Debug)]
        pub struct $name {
            $(
                $field : $ty, 
            )*
        }

        impl FromStr for $name {
            type Err = ();
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                let splits: Vec<$ty> = s.split(";")
                    .map( |x| x.parse().unwrap() )
                    .collect();
                let [
                    $(
                        $field,
                    )*
                ]: [$ty; ${count($field)}] = splits
                    .try_into()
                    .expect("Invalid name formatting");
                Ok(Self {
                    $(
                        $field,
                    )*
                })
            }
        }

    };
}

composite!(Name, TextList, family, given, additional, prefix, suffix);
composite!(Address, TextList, pobox, extension, street, locality, region, code, country);

// #[derive(Debug)]
// pub struct Name {
//     family: TextList,
//     given: TextList,
//     additional: TextList,
//     prefix: TextList,
//     suffix: TextList
// }
// impl FromStr for Name {
//     type Err = ();
//     fn from_str(s: &str) -> Result<Self, Self::Err> {
//         let splits: Vec<TextList> = s.split(";")
//             .map( |x| x.parse().unwrap() )
//             .collect();
//         let [ family, given, additional, prefix, suffix ]: [TextList; 5] = splits
//             .try_into()
//             .expect("Invalid name formatting");
//         Ok(Self { family, given, additional, prefix, suffix })
//     }
// }

