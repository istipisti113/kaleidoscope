use std::{io::{self, BufRead, BufReader, Read, StdinLock}, sync::Mutex};

use crate::lexer::Token::TokCharacter;

//use crate::IO;

// source: DeepSeek
//pub struct IO {
//    bytes: io::Bytes<BufReader<StdinLock<'static>>>
//}
//
//impl IO {
//    pub fn new() -> Self {
//        let stdin = io::stdin();
//        let reader = BufReader::new(stdin.lock());
//        Self { bytes: reader.bytes() }
//    }
//
//    pub fn getchar(&mut self) -> Option<char> {
//        self.bytes.next()?.ok().map(|b| b as char)
//    }
//}

#[derive(Clone, Debug, PartialEq)]
pub enum Token {
    Illegal,
    TokEof,
    TokDef,
    TokExtern,
    TokIdentifier(String),
    TokNumber(f64),
    TokCharacter(char),
    //RParen,
    //LParen,
    //LT,
    //GT,
    //EQ,
    //Plus,
    //Minus,
    //Star
}

static IDENTIFIER_STR: Mutex<String> = Mutex::new(String::new());
static NUM_VAL: Mutex<f64> = Mutex::new(0.0);
static NUM_STR: Mutex<String> = Mutex::new(String::new());
static LAST_CHAR: Mutex<Option<char>> = Mutex::new(Some(' '));

pub fn gettok() -> Token {
    //let mut last_char = Some(' ');
    //let mut identifier = String::new();
    //let mut number_string = String::new();
    let mut c: Option<char> = *LAST_CHAR.lock().unwrap();

    let identifier = &mut *IDENTIFIER_STR.lock().unwrap();
    *identifier = String::new();
    let number_string = &mut *NUM_STR.lock().unwrap();
    *number_string = String::new();

    while char::is_whitespace(c.unwrap()){
        match getchar() {
            Some(character) => {
                c=Some(character)
            },
            None => {
                println!("no character");
                return Token::TokEof
            }
        }
    }

    if char::is_alphabetic(c.unwrap()) {
        identifier.push(c.unwrap());

        c = getchar();
        while char::is_alphanumeric(c.unwrap()) {
            if c.unwrap()=='\n'{continue;}
            identifier.push(c.unwrap());
            c = getchar();
        }

        return match identifier.as_str() {
            "def" => {
                Token::TokDef
            },
            "extern" => Token::TokExtern,
            id => Token::TokIdentifier(id.to_string())
        }
    }

    if char::is_digit(c.unwrap(), 10) || c.unwrap() == '.' {
        let mut first = true;
        while first || char::is_digit(c.unwrap(), 10) || c.unwrap() == '.' {
            first = false;
            number_string.push(c.unwrap());
            IDENTIFIER_STR.lock().unwrap().push(c.unwrap());
            c = getchar();
        }

        match number_string.parse::<f64>() {
            Ok(number) => {
                *NUM_VAL.lock().unwrap() = number;
                return Token::TokNumber(number)
            },
            Err(_) => panic!("invalid number!"),
        }
    }

    if c.unwrap() == '#' {
        while c.unwrap() != '#' && c.unwrap() != '\n' && c.unwrap() != '\r' {
            c = getchar();
        }


        // TODO: this is probably wrong
        return gettok();
    }

    match c {
        //Some(character) => match character {
        //    '+' => return Token::Plus,
        //    '-' => return Token::Minus,
        //    '*' => return Token::Star,
        //    '<' => return Token::LT,
        //    '>' => return Token::GT,
        //    '(' => return Token::LParen,
        //    ')' => return Token::RParen,
        //    '=' => return Token::EQ,
        //    _ => return Token::TokEof
        //},
        Some(char) => Token::TokCharacter(char),
        None => return Token::TokEof
    }
}

// this is a sort of accurate equivalent, this shall return Option<char>
// TODO: future improvement
fn getchar() -> Option<char> {
    let mut buf = [0u8; 1];
    match io::stdin().read_exact(&mut buf) {
        Ok(_) => {
            return Some(buf[0] as char)
        } 
        Err(_) => {return None;}
    }
}
