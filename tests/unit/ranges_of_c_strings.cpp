// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <list>
#include <map>
#include <set>
#include <string>
#include <vector>
struct P {
  int v;
  P(int v) : v(v * 10) {}
};
int main(int argc, char **argv) {
  std::vector<std::string> args(argv + 1, argv + argc);
  std::cout << args.size() << '\n';
  const char *w[] = {"x", "yy", "z"};
  std::vector<std::string> a(w, w + 3);
  std::cout << a[1] << a.size() << '\n';
  a.insert(a.end(), w, w + 2);
  std::cout << a[4] << '\n';
  int n[] = {1, 2};
  std::vector<P> p(n, n + 2);
  p.insert(p.begin(), n, n + 1);
  std::cout << p[0].v << p[2].v << '\n';
  std::vector<double> d(n, n + 2);
  d.assign(n, n + 1);
  std::cout << d.size() << d[0] << '\n';
  std::set<std::string> st(w, w + 3);
  std::list<std::string> l(w, w + 2);
  std::cout << *st.begin() << l.back() << '\n';
  a.assign(w, w + 2);
  std::cout << a.size() << a[1] << '\n';
  std::vector<std::string> fl(l.begin(), l.end());
  std::string str(fl[1].begin(), fl[1].end());
  std::vector<char> vc(str.begin(), str.end());
  std::cout << vc.size() << str << '\n';
  std::vector<int> cv(str.begin(), str.end());
  std::cout << cv[0] << '\n';
}
