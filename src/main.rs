#![feature(macro_metavar_expr)]

mod property;
mod raw;
mod parse;

use property::Contact;
use parse::parse_file;

fn main() {
    let contacts = parse_file("sample.vcf");
    dbg!( &contacts );
}
