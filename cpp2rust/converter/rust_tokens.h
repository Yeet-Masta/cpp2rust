#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstddef>
#include <string_view>
#include <vector>

namespace cpp2rust {

// An identifier, keyword, number, literal or character of punctuation.
struct Token {
  size_t begin;
  size_t end;
  // The index of the token that closes this bracket.
  size_t close = 0;
  bool is_word = false;
};

std::vector<Token> Tokenize(std::string_view code);

// Sets the close of each opening bracket. False if they don't match.
bool MatchBrackets(std::string_view code, std::vector<Token> &tokens);

} // namespace cpp2rust
