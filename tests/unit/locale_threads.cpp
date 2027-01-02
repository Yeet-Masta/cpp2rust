// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Locales and streams that threads use.
#include <iostream>
#include <locale>
#include <sstream>
#include <string>
#include <thread>
#include <vector>
struct punct : std::numpunct<char> {
  char do_thousands_sep() const override { return '.'; }
  std::string do_grouping() const override { return "\3"; }
};
static int once() {
  static int made = [] {
    std::cout << "made\n";
    return 5;
  }();
  return made;
}
int main() {
  std::locale shared(std::locale::classic(), new punct);
  std::vector<std::thread> threads;
  std::vector<std::string> results(4);
  for (int t = 0; t < 4; t++)
    threads.emplace_back([&, t] {
      std::string all;
      for (int i = 0; i < 100; i++) {
        std::ostringstream out;
        out.imbue(t % 2 ? shared : std::locale(shared, new punct));
        out << 1000 * i + once() << ' '
            << std::use_facet<std::ctype<char>>(out.getloc()).toupper('a');
        all += out.str().substr(0, 1);
      }
      results[t] = all;
      std::cout << "line of text\n";
    });
  for (auto &t : threads)
    t.join();
  for (auto &r : results)
    std::cout << (r == results[0]) << r.size() << '\n';
}
