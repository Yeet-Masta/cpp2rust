// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Objects that are copied from a reference into a temporary.
#include <cstdio>
#include <stdexcept>
#include <string>
#include <utility>

struct Name {
  std::string text;
  Name(std::string text) : text(std::move(text)) {}
  const std::string &get() const { return text; }
  Name longer() const { return Name(text + "x"); }
};

struct Error : std::runtime_error {
  std::string message;
  Error(const std::string &what, const Name &name)
      : std::runtime_error(what),
        message(std::string("error: ") + std::runtime_error::what() + " [" +
                name.get() + "]") {}
};

struct Pair {
  Name first{"first"};
  Name other{"other"};
  Name pick(bool b) const { return b ? first : other; }
};

int main() {
  Name name("n");
  const std::string copy = name.longer().get();
  std::string assigned;
  assigned = name.longer().longer().get();
  Error error("what", name);
  Pair pair;
  Name a = pair.pick(true);
  Name b = pair.pick(false);
  Name c = pair.pick(true);
  printf("%s %s %s %s %s %s\n", copy.c_str(), assigned.c_str(),
         error.message.c_str(), a.text.c_str(), b.text.c_str(), c.text.c_str());
  return 0;
}
