// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <iterator>
#include <list>
#include <map>
#include <string>
#include <vector>

struct Sq {
  using value_type = int;
  using difference_type = long;
  using pointer = void;
  using reference = int;
  using iterator_category = std::input_iterator_tag;
  int i;
  int operator*() const { return i * i; }
  Sq &operator++() {
    ++i;
    return *this;
  }
  Sq operator++(int) {
    Sq t = *this;
    ++i;
    return t;
  }
  bool operator==(const Sq &o) const { return i == o.i; }
  bool operator!=(const Sq &o) const { return i != o.i; }
};
struct Ch {
  using value_type = std::string;
  using difference_type = long;
  using pointer = void;
  using reference = std::string;
  using iterator_category = std::input_iterator_tag;
  int i;
  std::string operator*() const { return std::string(i, 'a'); }
  Ch &operator++() {
    ++i;
    return *this;
  }
  Ch operator++(int) {
    Ch t = *this;
    ++i;
    return t;
  }
  bool operator==(const Ch &o) const { return i == o.i; }
  bool operator!=(const Ch &o) const { return i != o.i; }
};
struct Cc {
  using value_type = char;
  using difference_type = long;
  using pointer = void;
  using reference = char;
  using iterator_category = std::input_iterator_tag;
  int i;
  char operator*() const { return 'a' + i; }
  Cc &operator++() {
    ++i;
    return *this;
  }
  Cc operator++(int) {
    Cc t = *this;
    ++i;
    return t;
  }
  bool operator==(const Cc &o) const { return i == o.i; }
  bool operator!=(const Cc &o) const { return i != o.i; }
};

static void test_iv1() {
  std::vector<int> v(Sq{1}, Sq{5});
  v.insert(v.begin() + 1, Sq{7}, Sq{9});
  for (int x : v)
    printf("%d ", x);
  v.assign(Sq{2}, Sq{4});
  for (int x : v)
    printf("%d ", x);
  std::vector<std::string> s(Ch{0}, Ch{3});
  s.insert(s.end(), Ch{5}, Ch{6});
  for (auto &x : s)
    printf("[%s]", x.c_str());
  std::list<int> l(Sq{1}, Sq{3});
  printf("%d ", l.back());
  std::string t(Cc{0}, Cc{5});
  t.append(Cc{7}, Cc{9});
  t.insert(t.begin(), Cc{20}, Cc{22});
  printf("%s ", t.c_str());
  t.assign(Cc{1}, Cc{3});
  printf("%s\n", t.c_str());
}

int main() {
  test_iv1();
  return 0;
}
