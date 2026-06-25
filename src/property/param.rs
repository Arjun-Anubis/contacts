use std::str::FromStr;
macro_rules! typed {
    ($name:ident $(, $variant:ident )* ) => {
        #[derive(Debug)]
        pub enum $name {
            $( $variant, )*
        }
        impl FromStr for $name {
            type Err = ();
            fn from_str(s: &str) -> Result<Self, Self::Err> {
                match s {
                    $(
                        x if x.eq_ignore_ascii_case(stringify!($variant)) => Ok(Self::$variant),
                    )*
                    _ => Err(())
                }
            }
        }
        
    };
}
typed!( Value, Text, URI, Date, Time, DateTime, DateAndOrTime, Timestamp, Boolean,
    Integer, Float, UTCOffset, Language
 );
typed!( Type, Work, Home );

pub type MediaType = String;
pub type Calscale = String;

// parameter value types
#[macro_export]
macro_rules! type_of {
    (language) => {Language}; // BASE
    (value) => {Value};
    (pref) => {Integer};  // BASE
    (altid) => {Text}; // BASE
    (pid) => {FloatList}; // BASE
    (type_) => {Type};
    (media_type) => {MediaType};
    (calscale) => {Calscale};
    (sort_as) => {Text};
    (geo) => {URI}; // Base
    (tz) => {Timezone}; // Base
}

#[macro_export]
macro_rules! lookup {
    (language) => {"LANGUAGE"};
    (value) => {"VALUE"};
    (pref) => {"PREF"};
    (altid) => {"ALTID"};
    (pid) => {"PID"};
    (type_) => {"TYPE"};
    (media_type) => {"MEDIATYPE"};
    (calscale) => {"CALSCALE"};
    (sort_as) => {"SORT-AS"};
    (geo) => {"GEO"};
    (tz) => {"TZ"};
}