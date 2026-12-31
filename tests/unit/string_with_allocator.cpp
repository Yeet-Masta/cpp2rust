// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <string>
int main() {
  std::allocator<char> a;
  std::string s("abc", a), t(3, 'x', a), u(s, a), v(s, 1, a), w(a),
      x(s.begin(), s.end(), a), y({'a', 'b'}, a), z("hello", 2, a),
      q(std::move(u), a);
  std::cout << s << t << u << v << w << x << y << z << q << '\n';
}
