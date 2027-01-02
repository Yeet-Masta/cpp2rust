// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Members initialized from others, and from empty braces.
#include <cstdio>
#include <list>
#include <map>
#include <memory>
#include <optional>
#include <string>
#include <utility>
#include <vector>
// Members initialized with copies of others.
struct Paths {
  std::string name, path = name;
  std::vector<int> v, w = v;
  std::map<int, int> m, n = m;
  std::pair<std::string, int> p, q = p;
  std::optional<std::string> o, r = o;
  Paths(std::string s) : name(s), v{1, 2}, m{{1, 2}}, p(name, 3), o(name) {}
};
struct Copies {
  std::string a, b;
  std::vector<std::string> c, d;
  Copies(const char *s) : a(s), b(a), c{a, b}, d(c) {}
};
// Empty braces as the argument of a member's constructor.
struct Group {
  std::vector<int *> elements{};
  std::vector<std::string> names;
  std::list<int> l;
  Group() : names({}), l({}) {}
  explicit Group(bool) : elements({}), names({"x"}) {}
};
// A protected constructor of a library class that only a copy uses.
struct Node : std::enable_shared_from_this<Node> {
  virtual ~Node() = default;
  virtual std::shared_ptr<Node> clone() const = 0;
  int id = 1;
};
struct Leaf : Node {
  std::shared_ptr<Node> clone() const override {
    return std::make_shared<Leaf>(*this);
  }
};
int main() {
  Paths p("abc");
  printf("%s %zu %zu %s %s\n", p.path.c_str(), p.w.size(), p.n.size(),
         p.q.first.c_str(), p.r->c_str());
  Copies c("x");
  printf("%s %zu\n", c.b.c_str(), c.d.size());
  Group g, h(true);
  printf("%zu %zu %zu %zu\n", g.names.size(), g.elements.size(), h.names.size(),
         h.elements.size());
  std::shared_ptr<Node> leaf = std::make_shared<Leaf>();
  auto d = leaf->clone();
  printf("%d %ld %ld\n", d->id, d->shared_from_this().use_count(),
         leaf.use_count());
}
