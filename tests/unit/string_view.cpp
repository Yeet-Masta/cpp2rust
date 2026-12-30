#include <cassert>
#include <iostream>
#include <map>
#include <string>
#include <string_view>
#include <unordered_map>

using namespace std::literals;

constexpr std::string_view kName = "constant";
static_assert(kName.size() == 8);

static size_t count(std::string_view text, char c) {
  size_t n = 0;
  for (char x : text) {
    n += x == c;
  }
  return n;
}

static void views() {
  std::string text = "hello world";
  std::string_view view = text;
  assert(view.size() == 11 && view == "hello world" && !view.empty());
  assert(count(text, 'o') == 2 && count("ooo", 'o') == 3);
  // The view is of the characters of the string.
  text[0] = 'j';
  assert(view.front() == 'j' && view.data() == text.data());
  view.remove_prefix(1);
  view.remove_suffix(2);
  assert(view == "ello wor"sv && view.back() == 'r' && view.at(1) == 'l');
  assert(view.substr(5) == "wor" && view.substr(0, 4) == "ello");
  std::string backwards(view.rbegin(), view.rend());
  assert(backwards == "row olle");
}

static void search() {
  std::string_view view = "abcabc";
  assert(view.find("ca") == 2 && view.find('c', 3) == 5);
  assert(view.rfind("ab") == 3 && view.rfind('a', 2) == 0);
  assert(view.find("x") == std::string_view::npos);
  assert(view.find_first_of("xc") == 2 && view.find_last_of("ab") == 4);
  assert(view.find_first_not_of("ab") == 2);
  assert(view.find_last_not_of('c') == 4);
}

static void compare() {
  std::string_view a = "abc", b = "abd";
  assert(a < b && a != b && b >= a && a.compare(b) < 0);
  assert(a.compare(0, 2, b, 0, 2) == 0 && "abc" == a && a < "b");
  assert("ab"sv < a && "\xff"sv > a);
}

static void strings() {
  std::string text(kName);
  text += " "sv;
  text.append("view"sv).insert(0, "a "sv);
  assert(text == "a constant view" && text.find("view"sv) == 11);
  assert(text.compare(kName) < 0 && text != kName);
  std::string_view back = text;
  text = std::string(back.substr(2, 8));
  assert(text == kName);
  std::cout << kName << ' ' << "view"sv << '\n';
}

static void keys() {
  std::map<std::string_view, int> sorted{{"x", 1}, {"a", 2}};
  assert(sorted.begin()->first == "a" && sorted["x"] == 1);
  std::unordered_map<std::string_view, int> hashed;
  hashed["k"] = 4;
  assert(hashed["k"] == 4 && hashed.count("z") == 0);
}

int main() {
  views();
  search();
  compare();
  strings();
  keys();
  return 0;
}
