// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Library templates whose arguments are classes of a branch that is never
// taken.
#include <any>
#include <cstdio>
#include <functional>
#include <memory>
#include <variant>
template <typename T, typename V> bool bad(V &v) {
  struct X {
    operator T() const { throw 1; }
  };
  try {
    if (std::is_same_v<T, std::any>) {
      struct ThrowOnCopy {
        ThrowOnCopy() {}
        ThrowOnCopy(const ThrowOnCopy &) { throw 1; }
      } t;
      v.template emplace<std::any>(t);
    } else
      v.template emplace<T>(X{});
  } catch (int) {
    return v.valueless_by_exception();
  }
  return false;
}
int plain() { return 3; }
int main() {
  std::variant<int, std::any, std::shared_ptr<int>, std::function<int()>> v(3);
  printf("%d ", bad<std::any>(v));
  printf("%d ", bad<std::shared_ptr<int>>(v));
  printf("%d %zu\n", bad<std::function<int()>>(v), v.index());
  struct ThrowOnCopy {
    ThrowOnCopy() {}
    ThrowOnCopy(const ThrowOnCopy &) { throw 1; }
    ThrowOnCopy &operator=(const ThrowOnCopy &) { throw "no"; }
    ThrowOnCopy(ThrowOnCopy &&) noexcept {}
  };
  std::variant<int, ThrowOnCopy> v1(std::in_place_type<ThrowOnCopy>), v2(2);
  try {
    v2 = v1;
  } catch (int) {
    printf("%zu %d\n", v2.index(), std::get<0>(v2));
  }
  try {
    ThrowOnCopy toc;
    v2 = toc;
  } catch (int) {
    printf("%zu %d\n", v2.index(), std::get<0>(v2));
  }
  std::function<int()> f = plain;
  printf("%d %d %d\n", f.target<void>() == nullptr,
         f.target<int()>() == nullptr, (*f.target<int (*)()>())());
}
