// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// std::ios_base::failure, manipulators that read, and the state of positions.
#include <cstdio>
#include <iomanip>
#include <ios>
#include <iostream>
#include <sstream>
#include <string>

static void failures() {
  std::string s("no water");
  std::ios_base::failure a = std::ios_base::failure(s);
  std::ios_base::failure b(s);
  std::puts(a.what());
  std::puts(b.what());
  std::printf("%d\n", b.code() == std::io_errc::stream);
}

static void manipulators() {
  std::istringstream in("  7");
  int n;
  in >> std::setfill('x') >> n;
  std::cout << n << in.fill() << '\n';
  std::streampos p(3), q(4);
  std::cout << (p != q) << (p == q) << (p != 3) << '\n';
}

static void positions() {
  std::fpos<int> p;
  p.state(42);
  std::fpos<int> q = p + static_cast<std::streamoff>(1);
  std::printf("%d %ld\n", q.state(), (long)std::streamoff(q));
  std::fpos<std::mbstate_t> r(5);
  std::mbstate_t s{};
  r.state(s);
  s = r.state();
  std::printf("%ld %d\n", (long)std::streamoff(r), r != p.operator long());
}

int main() {
  failures();
  manipulators();
  positions();
}
