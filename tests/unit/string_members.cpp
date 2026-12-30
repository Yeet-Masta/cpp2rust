#include <cassert>
#include <string>
#include <utility>

static void construct() {
  std::string text = "hello";
  assert(std::string(text, 2) == "llo" && std::string(text, 1, 3) == "ell");
  assert(std::string({'a', 'b'}) == "ab");
}

static void modify() {
  std::string s = "abc";
  s.append("defg", 2).append(2, 'x').append({'y', 'z'});
  assert(s == "abcdexxyz");
  s.insert(1, 2, '-').insert(0, "0123", 2);
  assert(s == "01a--bcdexxyz");
  s.erase(s.begin(), s.begin() + 2);
  s.erase(1, 2);
  assert(s == "abcdexxyz" && *s.erase(s.begin()) == 'b');
  s.replace(0, 2, "BC").replace(s.size() - 1, 1, 3, 'Z');
  assert(s == "BCdexxyZZZ");
  s.assign("hello", 4);
  s.resize(6, '!');
  assert(s == "hell!!" && s.assign(3, 'k') == "kkk");
  s += {'a', 'b'};
  std::string other = "other";
  s.swap(other);
  assert(s == "other" && other == "kkkab");
  char buffer[4] = {};
  assert(s.copy(buffer, 3, 1) == 3 && std::string(buffer) == "the");
}

static void search() {
  const std::string s = "abcabc";
  assert(s.find("bcx", 0, 2) == 1 && s.rfind("ab") == 3);
  assert(s.find_first_of("cb") == 1 && s.find_last_of('a') == 3);
  assert(s.find_first_not_of("ab") == 2 && s.find_last_not_of("c") == 4);
  assert(s.find("abcabcabc") == std::string::npos);
  assert(s.compare("abd") < 0 && s.compare(3, 3, "abc") == 0);
  assert(s.at(2) == 'c' && s.capacity() >= s.size());
}

static void numbers() {
  size_t end = 0;
  assert(std::stoi("12x", &end) == 12 && end == 2);
  assert(std::stol("ff", nullptr, 16) == 255 && std::stoull("7") == 7);
  assert(std::stod("2.5e1", &end) == 25 && end == 5);
  assert(std::stof("-0.5") == -0.5f);
}

int main() {
  construct();
  modify();
  search();
  numbers();
  return 0;
}
