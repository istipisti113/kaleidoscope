use std::{collections::HashMap, sync::atomic::AtomicI32, sync::LazyLock};
use std::sync::Mutex;

use crate::lexer::{Token, gettok};

#[allow(dead_code)]
struct ExprAST {
}

struct NumberExprAST {
    number: f32
}

impl NumberExprAST {
    fn new(n: f32) -> NumberExprAST{
        NumberExprAST {number: n}
    }
}

struct VariableExprAST {
    name: String
}

impl VariableExprAST {
    fn new(str: String) -> VariableExprAST {
        VariableExprAST { name: str }
    }
}

struct BinaryExprAST {
    // TODO: replace with an enum
    op: char
}

impl BinaryExprAST {
    fn new(op: char) -> BinaryExprAST {
        BinaryExprAST { op: op }
    }
}

struct CallExprAST {
    callee: String,
    args: Vec<ExprAST>
}

impl CallExprAST {
    fn new(callee: String, args: Vec<ExprAST>) -> CallExprAST{
        CallExprAST {callee: callee, args: args}
    }
}

struct FunctionAST {
    name: String,
    args: Vec<ExprAST>,
    body: ExprAST
}


pub static CURR_TOK : Mutex<Token> = Mutex::new(Token::Illegal);

pub fn skip_token() {
    get_next_token();
}

pub fn get_next_token() -> Token{
    let tok = gettok();
    *CURR_TOK.lock().unwrap() = tok.clone();
    tok
}

//static BinopPrecedence : LazyLock<HashMap<char, i32>> = LazyLock::new(||{
//    HashMap::from([
//        ('<', 10),
//        ('+', 20),
//        ('-', 30),
//        ('*', 40),
//    ])
//});

fn get_tok_precedence(tok: &Token) -> i32 {
    match tok {
        Token::TokCharacter('<') => 10,
        Token::TokCharacter('+') | Token::TokCharacter('-') => 20,
        Token::TokCharacter('*') => 40,
        _ => -1,
    }
}

pub fn handle_definition() {
    //if parse_definition() {
    //    println!("parsed a function defintion");
    //} else {
    //    get_next_token();
    //}
    println!("debug: def parsed");
    skip_token();
}

pub fn handle_extern() {
    //if parse_extern() {
    //    println!("parsed an extern");
    //} else {
    //    get_next_token();
    //}
}

pub fn handle_top_level_expression() {
    //if parse_top_level_expression() {
    //    println!("parsed a top level expr");
    //} else {
    //    get_next_token();
    //}
}

//pub fn ParseNumberExpr(num: String) -> ExprAST {
pub fn ParseNumberExpr(num: String) {

}
