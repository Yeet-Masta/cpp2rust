// ADDITIONAL_COMPILE_FLAGS: -std=c++20
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Template parameters with all kinds of structural members.
#include <array>
#include <cstdio>
#include <string>
#include <tuple>
#include <utility>
enum class Color { red, green = 5 };
enum Plain : unsigned char { a = 1, b = 200 };
struct Base {
  int base;
  constexpr int get() const { return base; }
};
struct Inner {
  double d;
  float f;
  char c;
  bool ok;
};
static int global_value = 11;
static const int numbers[] = {4, 5, 6};
int twice(int x) { return 2 * x; }
struct Holder {
  int member = 21;
  int method() const { return member; }
};
static Holder holder;
struct All : Base {
  Inner inner[2];
  Color color;
  Plain plain;
  const int *pointer;
  const int *element;
  int *field;
  const int &ref;
  int (*function)(int);
  int Holder::*data;
  int (Holder::*method)() const;
  const void *null;
  long long big;
  unsigned char bytes[4];
  constexpr All(int n)
      : Base{n}, inner{{n * 0.5, 1.5f, 'x', true}, {}}, color(Color::green),
        plain(b), pointer(&global_value), element(&numbers[1]),
        field(&holder.member), ref(numbers[2]), function(&twice),
        data(&Holder::member), method(&Holder::method), null(nullptr),
        big(-5000000000), bytes{1, 2} {}
};
template <All X> void show() {
  printf("%d %d %.2f %.2f %c %d %.1f\n", X.get(), X.base, X.inner[0].d,
         X.inner[0].f, X.inner[0].c, X.inner[0].ok, X.inner[1].d);
  printf("%d %d %d %d %d %d %d %d %d %d %lld %d %d\n", X.color == Color::green,
         X.plain, *X.pointer, *X.element, *X.field, X.ref, X.function(4),
         holder.*X.data, (holder.*X.method)(), X.null == nullptr, X.big,
         X.bytes[1], X.bytes[3]);
}
union Either {
  int i;
  float f;
  constexpr Either(int i) : i(i) {}
  constexpr Either(float f) : f(f) {}
};
template <Either E> float either(bool is_float) { return is_float ? E.f : E.i; }
template <std::array<int, 3> A> int sum() {
  int s = 0;
  for (int x : A)
    s += x;
  return s;
}
template <std::pair<int, char> P> std::string pair() {
  return std::to_string(P.first) + P.second;
}
template <auto V> struct Value {
  static constexpr auto value = V;
  static constexpr const auto &object = V;
};
struct Empty {};
template <Empty E> int empty() {
  Empty copy = E;
  (void)copy;
  return sizeof(E);
}
template <std::size_t N> struct Name {
  char text[N];
  consteval Name(const char (&s)[N]) {
    for (std::size_t i = 0; i < N; ++i)
      text[i] = s[i];
  }
  constexpr bool operator==(const Name &) const = default;
};
template <Name Key, class T> struct Field {
  T value;
  template <Name Wanted> const T *get() const {
    if constexpr (sizeof(Wanted.text) == sizeof(Key.text)) {
      if constexpr (Wanted == Key)
        return &value;
    }
    return nullptr;
  }
};
int main() {
  show<All(3)>();
  printf("%.1f %.1f\n", either<Either(4)>(false), either<Either(2.5f)>(true));
  printf("%d %s\n", sum<std::array<int, 3>{1, 2, 3}>(),
         pair<std::pair<int, char>(7, 'z')>().c_str());
  printf("%d %d\n", Value<Base{9}>::value.base, Value<Base{9}>::object.get());
  printf("%d\n", &Value<Base{9}>::object == &Value<Base{9}>::object);
  printf("%d\n", &Value<Base{9}>::object == &Value<Base{8}>::object);
  printf("%d\n", empty<Empty{}>());
  Field<"width", int> width{640};
  printf("%d %d\n", *width.get<"width">(), width.get<"depth">() == nullptr);
}
