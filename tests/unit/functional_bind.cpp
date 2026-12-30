#include <cassert>
#include <functional>
#include <string>
#include <utility>

static int subtract(int a, int b) { return a - b; }

static void bind() {
  using namespace std::placeholders;
  auto swapped = std::bind(subtract, _2, _1);
  assert(swapped(1, 10) == 9);
  auto minus_one = std::bind(subtract, _2, 1);
  assert(minus_one(100, 7) == 6);

  // The bound arguments are copied, unless they are std::ref.
  int total = 5;
  auto copy = std::bind([](int &n, int a) { return n += a; }, total, _1);
  assert(copy(1) == 6 && copy(1) == 7 && total == 5);
  auto add =
      std::bind([](int &n, int a) { return n += a; }, std::ref(total), _1);
  assert(add(3) == 8 && total == 8);

  auto nested = std::bind(subtract, std::bind(subtract, _1, 1), _1);
  assert(nested(10) == -1);

  std::function<int(int)> function = std::bind(subtract, 50, _1);
  assert(function(8) == 42);

  std::string text = "a";
  auto append = std::bind(
      [](std::string s, const std::string &t) { return s + t; }, text, _1);
  assert(append("b") == "ab" && text == "a");
}

static void not_fn() {
  auto even = [](int n) { return n % 2 == 0; };
  auto odd = std::not_fn(even);
  assert(odd(3) && !odd(4));
}

static void mem_fn() {
  struct Point {
    int x;
  };
  Point p{3};
  auto x = std::mem_fn(&Point::x);
  x(p) = 4;
  assert(p.x == 4 && x(&p) == 4);
}

static void exchange() {
  int n = 1;
  assert(std::exchange(n, 2) == 1 && n == 2);
  std::string s = "old";
  std::string old = std::exchange(s, "new");
  assert(old == "old" && s == "new");
}

int main() {
  bind();
  not_fn();
  mem_fn();
  exchange();
  return 0;
}
