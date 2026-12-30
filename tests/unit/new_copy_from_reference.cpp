#include <cstdio>
#include <string>
#include <vector>
template <class T> T *mk(const T &v) { return new T(v); }
int main() {
  std::string s = "ab";
  std::string *p = mk(s);
  *p += "c";
  std::vector<int> v{1, 2};
  auto *q = mk(v);
  q->push_back(3);
  std::string *r = new std::string(s);
  std::string *e = new std::string();
  *e += "z";
  printf("%s %s %zu %s %s\n", s.c_str(), p->c_str(), q->size(), r->c_str(),
         e->c_str());
  delete p;
  delete q;
  delete r;
  delete e;
}
