// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Positions of std::cin, flags of std::cerr, and std::div.
#include <cstdio>
#include <cstdlib>
#include <iostream>
int main() {
  FILE *f = fopen("d6.txt", "w");
  fputs("12 ab\n34x\nlast line\n", f);
  fclose(f);
  freopen("d6.txt", "r", stdin);
  std::streampos p = std::cin.tellg();
  std::cout << std::streamoff(p) << '\n';
  std::cin.seekg(0, std::ios::end);
  std::streampos end = std::cin.tellg();
  std::cout << std::streamoff(end) << ' ' << ftell(stdin) << '\n';
  end += 2;
  end -= 1;
  std::cout << (end - p) << '\n';
  std::cin.seekg(3);
  std::cout << (char)std::cin.get() << std::cin.tellg() << (char)getchar()
            << '\n';
  std::cout << ((std::cerr.flags() & std::ios::unitbuf) != 0)
            << ((std::clog.flags() & std::ios::unitbuf) != 0) << '\n';
  ldiv_t a = std::div(17l, 5l);
  lldiv_t b = std::div(-17ll, 5ll);
  std::cout << a.quot << a.rem << b.quot << b.rem << '\n';
  std::remove("d6.txt");
}
