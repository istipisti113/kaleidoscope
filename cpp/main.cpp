#include <string>
#include <fstream>
#include <iostream>

static std::string IdentifierStr;
static double NumVal;

int main() {
  std::ifstream f("../fib.kal");

  if (!f.is_open()) {
    std::cerr << "error on opening the file!";
    return 1;
  }

  std::string string_buffer;
  while (std::getline(f, string_buffer)) {
    std::cout << string_buffer << std::endl;
  }

  f.close();
}
