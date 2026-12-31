// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <list>
#include <map>
#include <memory>
#include <scoped_allocator>
#include <vector>
template <class T> struct Arena {
  typedef T value_type;
  int id;
  explicit Arena(int i) : id(i) {}
  template <class U> Arena(const Arena<U> &other) : id(other.id) {}
  T *allocate(std::size_t n) { return std::allocator<T>().allocate(n); }
  void deallocate(T *p, std::size_t n) { std::allocator<T>().deallocate(p, n); }
};
template <class T, class U>
bool operator==(const Arena<T> &a, const Arena<U> &b) {
  return a.id == b.id;
}
template <class T, class U>
bool operator!=(const Arena<T> &a, const Arena<U> &b) {
  return a.id != b.id;
}
typedef std::vector<int, Arena<int>> Row;
typedef std::scoped_allocator_adaptor<Arena<Row>> Same;
typedef std::scoped_allocator_adaptor<Arena<Row>, Arena<int>> Inner;
int main() {
  std::vector<Row, Same> rows{Same(Arena<Row>(4))};
  rows.emplace_back(3, 7);
  rows.push_back(Row({1, 2}, Arena<int>(9)));
  for (const Row &row : rows)
    std::cout << row.get_allocator().id << ' ' << row.size() << ' '
              << row.back() << '\n';
  std::list<Row, Inner> list{Inner(Arena<Row>(1), Arena<int>(2))};
  list.emplace_back();
  list.back().push_back(5);
  list.push_front(list.back());
  for (const Row &row : list)
    std::cout << row.get_allocator().id << row[0] << '\n';
  std::cout << list.get_allocator().outer_allocator().id
            << list.get_allocator().inner_allocator().outer_allocator().id
            << '\n';
  typedef std::pair<const int, Row> Entry;
  typedef std::scoped_allocator_adaptor<Arena<Entry>> Map;
  std::map<int, Row, std::less<int>, Map> map{Map(Arena<Entry>(6))};
  map[3].push_back(1);
  map.emplace(4, Row(2, 8, Arena<int>(0)));
  for (const auto &entry : map)
    std::cout << entry.first << entry.second.get_allocator().id
              << entry.second.size() << '\n';
  std::vector<int, std::scoped_allocator_adaptor<std::allocator<int>>> plain;
  plain.push_back(3);
  std::cout << plain[0] << '\n';
}
