// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>
#include <map>
#include <string>
#include <vector>
struct F {
  std::string a = "x", b = "y";
  std::vector<int> v{1, 2}, w{3};
  std::string t[2];
};

struct W {
  F f;
  std::string out;
  void go() {
    out += f.a;
    f.a += f.b;
    f.b.append(f.a);
    f.v = f.w;
    f.a = f.b;
    f.v.insert(f.v.end(), f.w.begin(), f.w.end());
    f.a.insert(0, f.b);
  }
};
int test_0() {
  W w;
  w.go();
  std::cout << w.out << w.f.a << w.f.b << w.f.v.size() << "\n";
  return 0;
}

void app(std::string &x, const std::string &y) { x += y; }
int test_1() {
  F f;
  F *p = &f;
  p->a += p->b;
  app(f.a, f.b);
  app(f.a, f.a);
  std::string s = "q";
  app(s, s);
  s += s;
  std::cout << f.a << s << "\n";
  return 0;
}

int test_2() {
  std::vector<std::string> v{"a", "b"};
  v[0] += v[1];
  v[1].append(v[1]);
  v.push_back(v[0]);
  F f;
  f.t[0] += f.a;
  f.t[1] = f.t[0] + f.b;
  f.t[1] += f.t[0];
  F g;
  g.a += f.a;
  auto &r = v;
  r[0] += r[1];
  std::cout << v[0] << v[1] << v[2] << f.t[1] << g.a << "\n";
  return 0;
}

int test_3() {
  F f;
  F *p = &f;
  p->a.swap(p->b);
  std::swap(p->v, p->w);
  p->v.swap(p->w);
  if (p->a == p->b)
    return 1;
  p->a.assign(p->b);
  p->a.replace(0, 1, p->b);
  std::map<std::string, std::string> m;
  m["a"] += "z";
  auto *q = &m;
  (*q)["b"] += (*q)["a"];
  std::cout << p->a << p->b << p->v.size() << m["b"] << (p->a < p->b)
            << p->a.find(p->b) << "\n";
  return 0;
}

struct Node {
  std::string name;
  std::vector<Node> kids;
  std::vector<std::string> tags;
  std::map<std::string, std::string> m;
  void grow() {
    kids[kids.size() - 1].name += name;
    tags[tags.size() - 1] = tags[0];
    tags.push_back(tags.back());
    tags.back() += tags.front();
    m["k"] = tags[0];
    m["k"] += name;
    name += m["k"];
    name = name + name;
    tags.insert(tags.begin(), tags[1]);
    kids[0].tags.push_back(name);
    name.append(tags[0], 0, 1);
    if (name < tags[0])
      name = "bad";
  }
};
int test_4() {
  Node n;
  n.name = "n";
  n.kids.push_back(Node{"kid", {}, {}, {}});
  n.tags = {"a", "b"};
  n.grow();
  std::cout << n.name << ' ' << n.kids[0].name << ' ' << n.kids[0].tags[0];
  for (auto &t : n.tags)
    std::cout << ' ' << t;
  std::cout << ' ' << n.m["k"] << '\n';
  std::vector<std::vector<int>> vv{{1}, {2, 3}};
  vv[0] = vv[1];
  vv.push_back(vv[0]);
  vv[1].insert(vv[1].end(), vv[0].begin(), vv[0].end());
  vv[1][vv[1].size() - 1] = vv[1][0];
  std::cout << vv[1].size() << vv[2].size() << vv[1][3] << '\n';
  return 0;
}

struct Log {
  std::string out;
  int n = 3;
  std::vector<int> v{1, 2};
  std::string dash() {
    ++n;
    return std::string(n, '-');
  }
  std::string copy() const { return out; }
  void go() {
    out += dash();
    out += std::to_string(n) + copy();
    out.append(copy());
    out.insert(0, dash());
    v.push_back(v.size() + n);
    v.insert(v.begin(), copy().size());
  }
};
int test_5() {
  Log w;
  w.go();
  w.out += w.copy();
  Log *p = &w;
  p->out += p->dash();
  std::cout << w.out << w.v.size() << w.v[0] << w.v[3] << '\n';
  return 0;
}

int main() {
  test_0();
  test_1();
  test_2();
  test_3();
  test_4();
  test_5();
  return 0;
}
