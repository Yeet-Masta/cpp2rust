// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <deque>
#include <list>
#include <map>
#include <queue>
#include <set>
#include <vector>
class Pool {
public:
  void add(int i) {
    items_.emplace_back(i);
    writers_.push_back(&items_.back());
    set_.insert(Key{i});
    map_[Key{i}] = kBig;
    list_.push_back(Item(i));
    vector_.push_back(Item(i));
    queue_.push(Item(i));
  }
  int sum() const {
    int s = 0;
    for (auto it = items_.rbegin(); it != items_.rend(); ++it)
      s = s * 10 + it->i;
    for (auto *w : writers_)
      s += w->i;
    for (auto &k : set_)
      s += k.k;
    for (auto &[k, m] : map_)
      s += k.k * m;
    for (auto &l : list_)
      s += l.i;
    for (auto it = vector_.crbegin(); it != vector_.crend(); ++it)
      s += it->i;
    return s + queue_.front().i;
  }

private:
  enum Mode { kSmall, kBig };
  struct Item {
    explicit Item(int i) : i(i) {}
    int i;
  };
  struct Key {
    int k;
    bool operator<(const Key &o) const { return k < o.k; }
  };
  std::deque<Item> items_;
  std::deque<Item *> writers_;
  std::set<Key> set_;
  std::map<Key, Mode> map_;
  std::list<Item> list_;
  std::vector<Item> vector_;
  std::queue<Item> queue_;
};
int main() {
  Pool p;
  p.add(3);
  p.add(4);
  std::printf("%d\n", p.sum());
}
