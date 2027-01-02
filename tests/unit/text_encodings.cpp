// ADDITIONAL_COMPILE_FLAGS: -std=c++26
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The encodings of text.
#include <cstdio>
#include <text_encoding>
#include <unordered_map>
static void show(const std::text_encoding &e) {
  printf("%d '%s'", (int)e.mib(), e.name());
  int n = 0;
  for (const char *alias : e.aliases()) {
    if (n++ < 3)
      printf(" %s", alias);
  }
  printf(" %d\n", n);
}
int main() {
  show({});
  show(std::text_encoding("utf8"));
  show(std::text_encoding("Latin1"));
  show(std::text_encoding("iso-8859-01"));
  show(std::text_encoding("iso-8859-10"));
  show(std::text_encoding("nothing"));
  show(std::text_encoding(std::text_encoding::id::UTF16));
  constexpr auto literal = std::text_encoding::literal();
  show(literal);
  printf("%d%d\n", literal == std::text_encoding::id::UTF8,
         std::text_encoding("u.t.f-008") == literal);
  auto a = literal.aliases();
  printf("%d %s\n", a.begin() == a.end(), *(a.begin() + 1));
}
