// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// References to the same object.

#include <cstdio>
#include <functional>
#include <map>
#include <string>
#include <vector>
struct Pt {
  int x, y;
};
void bump(Pt &a, Pt &b) {
  a.x++;
  b.x++;
  std::swap(a.y, b.x);
  std::printf("%d %d\n", a.x, b.y);
}
struct Buf {
  char d[8];
  void copy(const Buf &o) {
    for (int i = 0; i < 7; ++i)
      d[i] = o.d[i + 1];
  }
  Buf &operator=(const Buf &o) {
    for (int i = 0; i < 8; ++i)
      d[i] = o.d[7 - i];
    return *this;
  }
};
void ins(std::vector<int> &v, const int &x) {
  v.insert(v.begin(), x);
  v.assign(3, v[0]);
  v.resize(5, v[1]);
}
void ap(std::string &s, const char *p) {
  s.append(p + 1);
  s.insert(1, p);
  s = p;
}
template <class T> void sw(T &a, T &b) {
  T t(std::move(a));
  a = std::move(b);
  b = std::move(t);
}
long f(int *a, const int *b, long *c) {
  *a = 5;
  *c = *b + 1;
  return *a;
}
struct Acc {
  int t = 0;
  Acc &add(const Acc &o) {
    t += o.t;
    t += o.t;
    return *this;
  }
  Acc &operator+=(const Acc &o) { return add(o); }
};
int main() {
  Pt p{1, 2};
  bump(p, p);
  Buf b{"abcdefg"};
  b.copy(b);
  std::printf("%s\n", b.d);
  b = b;
  std::printf("%d\n", b.d[7]);
  std::vector<int> v{7, 8};
  ins(v, v[1]);
  for (int i : v)
    std::printf("%d ", i);
  std::string s = "xyz";
  ap(s, s.c_str());
  std::printf("%s\n", s.c_str());
  std::string a = "q";
  sw(a, a);
  std::printf("[%zu]\n", a.size() * 0);
  int n = 1;
  long l;
  std::printf("%ld %ld\n", f(&n, &n, &l), l);
  Acc c;
  c.t = 3;
  c += c;
  c.add(c).add(c);
  std::printf("%d\n", c.t);
  std::map<int, int> m{{1, 2}};
  int &r = m[1];
  m[2] = r;
  r = m[2] + (r += 3);
  std::printf("%d %d\n", m[1], m[2]);
  int arr[4] = {1, 2, 3, 0};
  int i = 0;
  arr[i++] = i;
  arr[arr[2]] = arr[1] = 9;
  std::printf("%d %d %d\n", arr[0], arr[1], arr[3]);
  return 0;
}
