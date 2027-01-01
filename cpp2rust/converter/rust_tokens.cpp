// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/rust_tokens.h"

#include <llvm/ADT/StringExtras.h>

#include <algorithm>
#include <string>

namespace cpp2rust {
namespace {
bool IsWordChar(char c) { return llvm::isAlnum(c) || c == '_'; }

// The end of the string or character that ends with quote, from after its
// opening one.
size_t SkipQuoted(std::string_view code, size_t i, char quote) {
  while (i < code.size() && code[i] != quote) {
    i += code[i] == '\\' ? 2 : 1;
  }
  return i + 1;
}

// The end of a raw string, from its first # or opening quote, or i if there is
// none.
size_t SkipRawString(std::string_view code, size_t i) {
  auto quote = code.find_first_not_of('#', i);
  if (quote == std::string_view::npos || code[quote] != '"') {
    return i;
  }
  auto terminator = "\"" + std::string(quote - i, '#');
  auto end = code.find(terminator, quote + 1);
  return end == std::string_view::npos ? code.size() : end + terminator.size();
}

} // namespace

std::vector<Token> Tokenize(std::string_view code) {
  std::vector<Token> tokens;
  size_t i = 0;
  while (i < code.size()) {
    char c = code[i];
    if (llvm::isSpace(c)) {
      ++i;
      continue;
    }
    if (code.substr(i, 2) == "//") {
      i = std::min(code.find('\n', i), code.size());
      continue;
    }
    if (code.substr(i, 2) == "/*") {
      auto end = code.find("*/", i + 2);
      i = end == std::string_view::npos ? code.size() : end + 2;
      continue;
    }
    Token token{.begin = i, .end = i + 1};
    if (IsWordChar(c)) {
      token.is_word = true;
      while (token.end < code.size() && IsWordChar(code[token.end])) {
        ++token.end;
      }
      auto word = code.substr(i, token.end - i);
      // A prefix of a literal, which is a part of it.
      if (word == "r" || word == "br" || word == "cr") {
        token.end = SkipRawString(code, token.end);
      } else if ((word == "b" || word == "c") && token.end < code.size() &&
                 (code[token.end] == '"' || code[token.end] == '\'')) {
        token.end = SkipQuoted(code, token.end + 1, code[token.end]);
      }
    } else if (c == '"') {
      token.is_word = true;
      token.end = SkipQuoted(code, i + 1, c);
    } else if (c == '\'') {
      token.is_word = true;
      bool is_lifetime =
          i + 2 < code.size() && IsWordChar(code[i + 1]) && code[i + 2] != '\'';
      if (is_lifetime) {
        while (token.end < code.size() && IsWordChar(code[token.end])) {
          ++token.end;
        }
      } else {
        token.end = SkipQuoted(code, i + 1, c);
      }
    }
    token.end = std::min(token.end, code.size());
    tokens.push_back(token);
    i = token.end;
  }
  return tokens;
}

bool MatchBrackets(std::string_view code, std::vector<Token> &tokens) {
  std::vector<size_t> open;
  for (size_t i = 0; i < tokens.size(); ++i) {
    if (tokens[i].is_word) {
      continue;
    }
    auto c = code[tokens[i].begin];
    if (c == '(' || c == '[' || c == '{') {
      open.push_back(i);
    } else if (c == ')' || c == ']' || c == '}') {
      if (open.empty()) {
        return false;
      }
      tokens[open.back()].close = i;
      open.pop_back();
    }
  }
  return open.empty();
}
} // namespace cpp2rust
