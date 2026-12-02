#include <cctype>
#include <cstdio>
#include "lexer.h"

std::string IdentifierStr;
double NumVal;
int CurTok;

int gettok() {
  // on calling the function it will iterate until it finds a non-whitespace character
  static int LastChar = ' ';
  while (isspace(LastChar)) {
    LastChar = getchar();
  }

  // if the character is alphanumerical, it keeps adding the characters to the token,
  // at the end checking for keyword matches
  if (isalpha(LastChar)) { // [a-zA-Z][a-zA-Z0-9]
    IdentifierStr = LastChar;
    while (isalnum((LastChar = getchar()))) {
      IdentifierStr += LastChar;
    }

    if (IdentifierStr == "def") {
      return tok_def;
    } else if (IdentifierStr == "extern") {
      return tok_extern;
    } else {return tok_identifier;}
  }

  if (isdigit(LastChar) || LastChar== '.') { // Number : [0-9.]+
    std::string NumStr;
    do {
      NumStr += LastChar;
      LastChar = getchar();
    } while (isdigit(LastChar) || LastChar == '.');
    return tok_number;
  }

  if (LastChar == '#') {
    do {
      LastChar = getchar();
    } while (LastChar !=EOF && LastChar != '\n' && LastChar != '\r');
    if (LastChar != EOF) return gettok();

  }
  if (LastChar == EOF) return tok_eof;

  // if nothing matches we return the character as is
  int ThisChar = LastChar;
  LastChar = getchar();
  return ThisChar;
}
