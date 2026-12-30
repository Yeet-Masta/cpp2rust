#include <algorithm>
#include <cstdio>
#include <deque>
#include <iostream>
#include <iterator>
#include <list>
#include <set>
#include <sstream>
#include <string>
#include <vector>
int main() {
  std::vector<int> v{3, 1, 2};
  std::copy(v.begin(), v.end(), std::ostream_iterator<int>(std::cout, ", "));
  std::cout << "\n";
  std::istringstream in("4 5 6 x");
  std::vector<int> w((std::istream_iterator<int>(in)),
                     std::istream_iterator<int>());
  for (int x : w)
    printf("%d ", x);
  fflush(stdout);
  std::list<int> l;
  std::copy(v.begin(), v.end(), std::front_inserter(l));
  for (int x : l)
    printf("%d ", x);
  std::set<int> s;
  std::copy(w.begin(), w.end(), std::inserter(s, s.end()));
  for (int x : s)
    printf("%d ", x);
  std::vector<int> o;
  std::transform(v.begin(), v.end(), std::back_inserter(o),
                 [](int x) { return x * x; });
  std::copy_if(w.begin(), w.end(), std::back_inserter(o),
               [](int x) { return x % 2 == 0; });
  std::copy(v.begin(), v.end(), std::inserter(o, o.begin() + 1));
  for (int x : o)
    printf("%d ", x);
  std::string str;
  std::copy_n("hello", 3, std::back_inserter(str));
  printf("%s\n", str.c_str());
  std::deque<std::string> d;
  auto bi = std::back_inserter(d);
  *bi++ = "a";
  *bi = "b";
  printf("%zu %s\n", d.size(), d.back().c_str());
  std::istringstream ws("one two two");
  std::set<std::string> u{std::istream_iterator<std::string>(ws),
                          std::istream_iterator<std::string>()};
  for (auto &x : u)
    printf("%s ", x.c_str());
  printf("\n");
  return 0;
}
