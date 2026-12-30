// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <any>
#include <cstdio>
#include <map>
#include <memory>
#include <string>
#include <typeindex>
#include <typeinfo>
#include <unordered_map>
#include <vector>
struct B {
  virtual ~B() {}
  const char *self() const { return typeid(*this).name(); }
};
struct D : B {
  D() { printf("ctor %s\n", self()); }
};
struct Other {
  virtual void f() {}
  int x = 0;
};
struct M : Other, D {};
template <class T> struct Box {};
namespace ns {
enum class E { A };
struct S {};
} // namespace ns
template <class T> const char *name_of() { return typeid(T).name(); }
int calls = 0;
B &get(B &b) {
  ++calls;
  return b;
}
int main() {
  D d;
  B &b = d;
  M m;
  B *pm = &m;
  const D cd;
  printf("%d %d\n", typeid(b) == typeid(D), typeid(int) == typeid(long));
  printf("%s %s %s %s\n", typeid(*pm).name(), typeid(pm).name(),
         typeid(const int &).name(), typeid(cd).name());
  printf("%s %s %s\n", name_of<Box<ns::E>>(), name_of<int (*)(char, ns::S)>(),
         name_of<int[3]>());
  printf("%s %s\n", typeid(std::string).name(), name_of<std::vector<int>>());
  printf("%d\n", &typeid(int) == &typeid(int));
  typeid(get(b));
  typeid(get(b)).name();
  printf("%d\n", calls);
  typeid(++calls).name();
  printf("%d\n", calls);
  printf("%d %d\n", typeid(int) != typeid(char),
         typeid(int).before(typeid(int)));
  printf("%d\n", typeid(int).hash_code() == typeid(const int).hash_code());
  std::unordered_map<std::type_index, std::string> names{{typeid(int), "int"},
                                                         {typeid(D), "D"}};
  names[std::type_index(typeid(double))] = "double";
  printf("%s %s %zu\n", names[typeid(b)].c_str(), names.at(typeid(1.5)).c_str(),
         names.size());
  std::map<std::type_index, int> order;
  order[typeid(int)] = 1;
  order[typeid(int)]++;
  order[typeid(char)] = 5;
  printf("%zu %d\n", order.size(), order[typeid(int)]);
  std::any a = 3.5;
  printf("%s %d\n", a.type().name(), a.type() == typeid(double));
  a.reset();
  printf("%s\n", a.type().name());
  B *null = nullptr;
  try {
    printf("%s\n", typeid(*null).name());
  } catch (const std::bad_typeid &e) {
    printf("%s\n", e.what());
  }
  std::unique_ptr<B> up = std::make_unique<M>();
  printf("%d\n", typeid(*up) == typeid(M));
}
