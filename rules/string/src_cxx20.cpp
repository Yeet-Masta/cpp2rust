// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <compare>
#include <string>

std::strong_ordering f82(const std::string &a, const std::string &b) {
  return a <=> b;
}

std::strong_ordering f83(const std::string &a, const char *b) {
  return a <=> b;
}
