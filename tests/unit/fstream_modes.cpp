#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <iterator>
#include <string>
#include <vector>
int main() {
  const char *fn = "test_fstream_modes.txt";
  {
    std::ofstream f(fn);
    f << "hello " << 42 << "\nline two\n";
    if (!f)
      return 1;
  }
  {
    std::ofstream f(fn, std::ios::app);
    f << "more" << std::endl;
    f.close();
    std::cout << f.is_open() << "\n";
  }
  {
    std::ifstream f(fn);
    std::string l;
    int n = 0;
    while (std::getline(f, l))
      std::cout << ++n << ' ' << l << '\n';
  }
  {
    std::ifstream f{std::string(fn)};
    std::string w;
    int i;
    f >> w >> i;
    std::cout << w << i << '\n';
    f.ignore(100, '\n');
    std::getline(f, w);
    std::cout << w << (char)f.peek() << f.tellg() << '\n';
  }
  {
    std::ifstream f(fn);
    std::string all((std::istreambuf_iterator<char>(f)),
                    std::istreambuf_iterator<char>());
    std::cout << all.size() << '\n';
  }
  {
    std::ifstream f(fn, std::ios::binary | std::ios::ate);
    auto sz = f.tellg();
    f.seekg(0, std::ios::beg);
    std::vector<char> b((size_t)sz);
    f.read(b.data(), sz);
    std::cout << sz << ' ' << f.gcount() << b[1] << '\n';
  }
  {
    std::ifstream f("/nonexistent/x");
    std::cout << f.is_open() << !f << f.good() << '\n';
  }
  {
    std::fstream f(fn, std::ios::in | std::ios::out);
    f.seekp(0);
    f << "J";
    f.seekg(0);
    char c;
    int k = 0;
    while (f.get(c))
      k += c == 'J';
    std::cout << k << f.eof() << '\n';
  }
  std::vector<int> v{1, 2, 3};
  std::copy(v.begin(), v.end(), std::ostream_iterator<int>(std::cout, ", "));
  std::cout << '\n';
  std::remove(fn);
}
