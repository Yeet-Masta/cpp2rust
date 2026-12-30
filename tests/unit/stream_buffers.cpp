// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <cstdio>
#include <fstream>
#include <iostream>
#include <iterator>
#include <sstream>
#include <string>
#include <vector>
struct CoutRedirect {
  std::streambuf *old;
  explicit CoutRedirect(std::streambuf *b) : old(std::cout.rdbuf(b)) {}
  ~CoutRedirect() { std::cout.rdbuf(old); }
};
void say(int n) { std::cout << "said " << n << std::endl; }
int main() {
  {
    std::ofstream o("/tmp/n1.txt");
    o << "hello world\nline two\n";
  }
  std::ifstream in("/tmp/n1.txt");
  std::string all((std::istreambuf_iterator<char>(in)),
                  std::istreambuf_iterator<char>());
  std::cout << all.size() << in.eof() << '\n';
  in.clear();
  in.seekg(0);
  std::stringstream ss;
  ss << in.rdbuf();
  std::cout << ss.str();
  std::copy(all.begin(), all.end(), std::ostreambuf_iterator<char>(std::cout));
  std::istringstream is("a b c");
  std::vector<char> v;
  std::copy(std::istreambuf_iterator<char>(is), {}, std::back_inserter(v));
  std::cout << v.size() << '\n';
  std::vector<char> w{std::istreambuf_iterator<char>(ss),
                      std::istreambuf_iterator<char>()};
  std::cout << w.size() << '\n';
  std::ostringstream cap;
  {
    CoutRedirect r(cap.rdbuf());
    say(3);
    std::cout << std::hex << 255 << std::dec;
  }
  std::cout << "[" << cap.str() << "]\n";
  std::istringstream input("7 8 word\nrest of line\n");
  auto *old = std::cin.rdbuf(input.rdbuf());
  int a, b;
  std::string s;
  std::cin >> a >> b >> s;
  std::cin.ignore();
  std::string l;
  std::getline(std::cin, l);
  std::cout << a + b << s << '|' << l << '|' << std::cin.good() << '\n';
  std::cin.get();
  std::cout << std::cin.eof() << '\n';
  std::cin.rdbuf(old);
  std::cout << std::cin.good() << '\n';
  std::stringbuf sb;
  std::ostream os(&sb);
  os << "to buf " << 1.5;
  std::cout << sb.str() << '\n';
  std::streambuf *p = os.rdbuf();
  std::cout << (p == &sb) << (char)p->sgetc() << (char)p->sbumpc()
            << (char)p->snextc() << p->in_avail() << '\n';
  p->sputn("xyz", 3);
  p->sputc('!');
  std::cout << sb.str() << '\n';
  char buf[4];
  std::cout << p->sgetn(buf, 3) << std::string(buf, 3) << (char)p->sungetc()
            << '\n';
  std::ostringstream none;
  std::istringstream empty("");
  none << empty.rdbuf();
  std::cout << none.fail() << '\n';
  std::ofstream f("/tmp/n1b.txt");
  std::ostream &out = f;
  out << std::ifstream("/tmp/n1.txt").rdbuf();
  f.close();
  std::ifstream back("/tmp/n1b.txt");
  std::string line;
  while (std::getline(back, line))
    std::cout << line << ';';
  std::cout << '\n';
  std::remove("/tmp/n1.txt");
  std::remove("/tmp/n1b.txt");
}
