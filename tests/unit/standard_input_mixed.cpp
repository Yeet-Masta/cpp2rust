// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Reads of the standard input with both libraries.
#include <cstdio>
#include <iostream>
#include <string>
int main() {
  FILE *f = fopen("c3.txt", "w");
  fputs("12 ab\n34x\nlast line\n", f);
  fclose(f);
  freopen("c3.txt", "r", stdin);
  int n;
  std::cin >> n;
  int c = getchar();
  std::cout << n << ' ' << c << '\n';
  std::cin.get();
  std::cin.unget();
  c = getchar();
  std::cout << (char)c << (char)std::cin.peek() << (char)getchar() << '\n';
  scanf("%d", &n);
  std::string s;
  std::cin >> s;
  std::cout << n << s << '\n';
  std::cin.ignore();
  std::getline(std::cin, s);
  std::cout << s << getchar() << '\n';
  std::cin.clear();
  std::cout << std::cin.get() << std::cin.eof() << '\n';
  std::remove("c3.txt");
}
