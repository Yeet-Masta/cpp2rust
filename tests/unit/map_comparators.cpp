#include <cassert>
#include <functional>
#include <map>
#include <string>

// The maps of std::less have translation rules; the others are a class of the
// library that is written in C++.
struct Magnitude {
  bool operator()(int a, int b) const {
    return (a < 0 ? -a : a) < (b < 0 ? -b : b);
  }
};

static void greater() {
  std::map<int, int, std::greater<int>> m{{1, 1}, {5, 5}, {3, 3}};
  m[4] = 4;
  m.at(1) = 9;
  int digits = 0;
  for (const auto &entry : m) {
    digits = digits * 10 + entry.first;
  }
  assert(digits == 5431 && m[1] == 9 && m.size() == 4);
  assert(m.lower_bound(2)->first == 1 && m.upper_bound(5)->first == 4);
  assert(!m.insert({3, 0}).second && !m.try_emplace(3, 0).second);
  assert(!m.insert_or_assign(3, 7).second && m[3] == 7);

  auto copy = m;
  assert(copy == m && !(copy < m));
  copy.erase(5);
  assert(copy != m && copy.begin()->first == 4);
  assert(m.value_comp()(*m.begin(), *m.find(1)));
}

static void equivalent_keys() {
  std::map<int, char, Magnitude> m;
  m[-3] = 'a';
  m[2] = 'b';
  m[3] = 'c';
  assert(m.size() == 2 && m.begin()->first == 2);
  assert(m.rbegin()->first == -3 && m.rbegin()->second == 'c');
}

static void transparent() {
  std::map<std::string, int, std::less<>> m{{"b", 2}, {"a", 1}};
  assert(m.count("a") == 1 && m.find("b")->second == 2);
  assert(m.find("c") == m.end());
}

int main() {
  greater();
  equivalent_keys();
  transparent();
  return 0;
}
