use std::str::FromStr;

macro_rules! listify {
    ($list_type:ident , $data_type:ident) => {
        #[derive(Debug)]
        pub struct $list_type {
            data: Vec< $data_type >
        }
        impl FromStr for $list_type {
            type Err = ();
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                Ok(
                    Self {
                        data: s.split(',').map(|x| x.trim().to_string().parse().unwrap()).collect()
                    }
                )
            }
        }
        
    };
}


pub type Text = String;
listify!(TextList, Text);

#[derive(Debug)]
pub struct Date {
    year: Option<u32>,
    month: Option<u32>,
    day: Option<u32>
}


pub struct Time {
    hour: Option<u32>,
    minute: Option<u32>,
    second: Option<u32>
}
pub struct DateTime {
    date: Date, 
    time: Time
}

pub enum DateAndOrTime {
    Date(Date),
    Time(Time),
    DateTime(DateTime)
}
// pub struct Timestamp;
pub type Timstamp = String;
pub type Timezone = String;

pub type Boolean = bool;
pub type Integer = i64;
pub type Float = f64;
listify!(FloatList, Float);
pub type URI = String;
pub struct UTCOffset;
pub type Language = String;
