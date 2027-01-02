// ADDITIONAL_COMPILE_FLAGS: -std=gnu++98
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// A stream buffer in a program in C++98.
#include <algorithm>
#include <cassert>
#include <cmath>
#include <cstring>
#include <deque>
#include <exception>
#include <fstream>
#include <functional>
#include <iomanip>
#include <iostream>
#include <streambuf>
struct buf : std::streambuf {
  int overflow(int c) { return putchar(c); }
};
#include <bitset>
#include <complex>
#include <limits>
#include <list>
#include <locale>
#include <map>
#include <memory>
#include <new>
#include <numeric>
#include <queue>
#include <set>
#include <sstream>
#include <stack>
#include <stdexcept>
#include <string>
#include <typeinfo>
#include <utility>
#include <valarray>
#include <vector>
struct my : std::exception {
  const char *what() const throw() { return "my"; }
};
struct thrower : std::runtime_error {
  thrower() : std::runtime_error("thrown") {}
  ~thrower() throw() {}
};
int main() {
  buf b;
  std::ostream os(&b);
  os << "via buf " << 42 << std::endl;
  try {
    throw my();
  } catch (const std::exception &e) {
    std::cout << e.what() << '\n';
  }
  try {
    throw thrower();
  } catch (const std::exception &e) {
    std::cout << e.what() << '\n';
  }
  std::vector<int> v(3, 2);
  v.push_back(1);
  std::sort(v.begin(), v.end(), std::greater<int>());
  std::map<std::string, int> m;
  m["a"] = std::accumulate(v.begin(), v.end(), 0);
  m.insert(std::make_pair(std::string("b"), 3));
  for (std::map<std::string, int>::const_iterator i = m.begin(); i != m.end();
       ++i)
    std::cout << i->first << '=' << std::setw(4) << i->second << '\n';
  std::auto_ptr<int> p(new int(5));
  std::auto_ptr<int> q(p);
  std::cout << (p.get() == 0) << *q << '\n';
  std::ostringstream o;
  o << std::hex << 255 << std::endl;
  std::cout << o.str();
  std::list<int> l(v.begin(), v.end());
  l.remove_if(std::bind2nd(std::equal_to<int>(), 2));
  std::cout << l.size() << '\n';
  std::priority_queue<int> pq;
  pq.push(1);
  pq.push(7);
  std::cout << pq.top() << '\n';
  std::set<int> s(v.begin(), v.end());
  std::cout << s.size()
            << std::count_if(v.begin(), v.end(),
                             std::not1(std::bind1st(std::less<int>(), 1)))
            << '\n';
  std::complex<double> c(1, 2);
  std::cout << c * c << std::bitset<4>(5) << std::numeric_limits<int>::max()
            << '\n';
  std::valarray<int> va(3);
  va += 2;
  std::cout << va.sum() << std::abs(-2.5) << '\n';
  std::pair<int, int> pp(1, 2);
  std::swap(pp.first, pp.second);
  std::cout << pp.first << typeid(int).name() << '\n';
  std::string str("hello");
  std::transform(str.begin(), str.end(), str.begin(), ::toupper);
  std::cout << str << str.find('L') << '\n';
}
