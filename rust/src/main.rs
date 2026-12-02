use std::io::Write;

use crate::{lexer::Token::{Illegal, TokCharacter, TokDef, TokEof, TokExtern}, 
    parser::{
        handle_top_level_expression,
        handle_extern,
        handle_definition,
        skip_token
    }};

mod lexer;
mod parser;

//use std::cell::LazyCell;
//const IO : LazyCell<lexer::IO> = LazyCell::new(||{lexer::IO::new()});

fn mainloop() {
    loop {
        print!("ready> ");

        let tok = parser::CURR_TOK.lock().unwrap().clone();
        match tok {
            Illegal => {println!("illegal token {:?}", tok)}
            //TokEof => return,
            TokDef => handle_definition(),
            //TokExtern => handle_extern(),
            //TokCharacter(';') => skip_token(),
            //_ => handle_top_level_expression(),
            _ => {
                println!("{:?}", tok);
                skip_token();
            }
        }
    }
}

fn main() {
    print!("ready> ");
    std::io::stdout().flush().unwrap();
    skip_token();
    mainloop();
}
