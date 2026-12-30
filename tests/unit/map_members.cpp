#include <cassert>
#include <iterator>
#include <map>
#include <string>
#include <utility>
#include <vector>

static std::string text(const std::map<int, char> &m) {
  std::string out;
  for (const auto &entry : m) {
    out += static_cast<char>('0' + entry.first);
    out += entry.second;
  }
  return out;
}

static void construct() {
  std::map<int, char> list{{3, 'c'}, {1, 'a'}, {2, 'b'}, {1, 'z'}};
  assert(text(list) == "1a2b3c");
  std::map<int, char> range(list.begin(), list.find(3));
  assert(text(range) == "1a2b");
  range = {{4, 'd'}};
  assert(text(range) == "4d");
}

static void insert() {
  std::map<int, char> m;
  assert(m.empty());
  std::pair<const int, char> value(1, 'a');
  assert(m.insert(value).second && !m.insert({1, 'b'}).second);
  m.insert(std::make_pair(5, 'e'));
  assert(m.insert(m.end(), {7, 'g'})->first == 7);
  std::vector<std::pair<int, char>> more{{2, 'b'}, {5, 'z'}};
  m.insert(more.begin(), more.end());
  m.insert({{3, 'c'}, {4, 'd'}});
  assert(text(m) == "1a2b3c4d5e7g");
  assert(!m.insert_or_assign(1, 'A').second && m.at(1) == 'A');
  assert(m.insert_or_assign(6, 'f').second && !m.try_emplace(6, 'x').second);
}

static void lookup() {
  std::map<int, char> m{{1, 'a'}, {3, 'c'}, {5, 'e'}};
  const auto &constant = m;
  assert(m.count(3) == 1 && m.count(4) == 0);
  assert(m.lower_bound(3)->first == 3 && m.upper_bound(3)->first == 5);
  assert(constant.lower_bound(4)->first == 5);
  assert(constant.upper_bound(5) == constant.end());
  auto range = m.equal_range(3);
  assert(std::distance(range.first, range.second) == 1);
  range.first->second = 'C';
  assert(m[3] == 'C' && m.key_comp()(1, 2));
}

static void erase() {
  std::map<int, char> m{{1, 'a'}, {2, 'b'}, {3, 'c'}, {4, 'd'}};
  assert(m.erase(m.begin(), m.find(3))->first == 3 && text(m) == "3c4d");
  std::map<int, char> other{{9, 'i'}};
  m.swap(other);
  assert(text(m) == "9i" && text(other) == "3c4d");
  m.clear();
  assert(m.empty() && m.begin() == m.end());
}

static void compare() {
  std::map<int, char> a{{1, 'a'}, {2, 'b'}};
  std::map<int, char> b = a;
  assert(a == b && !(a != b) && a <= b);
  b[2] = 'c';
  assert(a != b && a < b && b > a);
}

static void reverse() {
  std::map<std::string, int> m{{"a", 1}, {"b", 2}, {"c", 3}};
  std::string keys;
  for (auto it = m.rbegin(); it != m.rend(); ++it) {
    keys += it->first;
    it->second *= 2;
  }
  assert(keys == "cba" && m["c"] == 6 && m.crbegin()->second == 6);
}

int main() {
  construct();
  insert();
  lookup();
  erase();
  compare();
  reverse();
  return 0;
}
