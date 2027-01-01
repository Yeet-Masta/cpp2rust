// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/parens.h"

#include <llvm/ADT/StringExtras.h>
#include <llvm/ADT/StringSwitch.h>

#include <algorithm>
#include <cstddef>
#include <string_view>
#include <utility>
#include <vector>

namespace cpp2rust {
namespace {
// An identifier, keyword, number, literal or character of punctuation.
struct Token {
  size_t begin;
  size_t end;
  // The index of the token that closes this bracket.
  size_t close = 0;
  bool is_word = false;
};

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

class ParenRemover {
public:
  explicit ParenRemover(std::string code)
      : code_(std::move(code)), tokens_(Tokenize(code_)) {}

  std::string Run() && {
    if (!MatchBrackets()) {
      return std::move(code_);
    }
    std::vector<size_t> removed;
    for (size_t i = 1; i < tokens_.size(); ++i) {
      if (Is(i, '(') && IsRedundant(i)) {
        removed.push_back(tokens_[i].begin);
        removed.push_back(tokens_[tokens_[i].close].begin);
      }
    }
    for (auto pos : removed) {
      code_[pos] = ' ';
    }
    return std::move(code_);
  }

private:
  std::string_view Text(size_t i) const {
    return std::string_view(code_).substr(tokens_[i].begin,
                                          tokens_[i].end - tokens_[i].begin);
  }

  bool Is(size_t i, char c) const {
    return i < tokens_.size() && !tokens_[i].is_word &&
           code_[tokens_[i].begin] == c;
  }

  bool IsAnyOf(size_t i, std::string_view chars) const {
    return i < tokens_.size() && !tokens_[i].is_word &&
           chars.contains(code_[tokens_[i].begin]);
  }

  // Whether the character of token i continues the operator of the one before.
  bool IsJoined(size_t i) const {
    return i > 0 && !tokens_[i - 1].is_word &&
           tokens_[i - 1].end == tokens_[i].begin;
  }

  bool MatchBrackets() {
    std::vector<size_t> open;
    for (size_t i = 0; i < tokens_.size(); ++i) {
      if (IsAnyOf(i, "([{")) {
        open.push_back(i);
      } else if (IsAnyOf(i, ")]}")) {
        if (open.empty()) {
          return false;
        }
        tokens_[open.back()].close = i;
        open.pop_back();
      }
    }
    return open.empty();
  }

  // Whether token i is the end of = or an operator like +=.
  bool IsAssignment(size_t i) const {
    if (!Is(i, '=')) {
      return false;
    }
    if (!IsJoined(i)) {
      return true;
    }
    if (IsAnyOf(i - 1, "<>")) {
      // <<= or >>=, but not <= or >=
      return IsJoined(i - 1) && Text(i - 2) == Text(i - 1);
    }
    return IsAnyOf(i - 1, "+-*/%^&|");
  }

  // Whether the expression between the parentheses would end with its first
  // block as a statement, before its actual end.
  bool EndsWithFirstBlock(size_t open) const {
    auto i = open + 1;
    auto close = tokens_[open].close;
    // The ones that are directly in them are removed.
    while (Is(i, '(') && tokens_[i].close + 1 == close) {
      close = tokens_[i].close;
      ++i;
    }
    bool is_label = code_[tokens_[i].begin] == '\'' && Is(i + 1, ':');
    if (!is_label && !Is(i, '{') &&
        !llvm::StringSwitch<bool>(Text(i))
             .Cases({"if", "match", "unsafe", "loop", "while", "for", "const",
                     "async"},
                    true)
             .Default(false)) {
      return false;
    }
    while (i < close) {
      if (!IsAnyOf(i, "([{")) {
        ++i;
        continue;
      }
      bool is_block = Is(i, '{');
      i = tokens_[i].close + 1;
      if (is_block && i != close && Text(i) != "else") {
        return true;
      }
    }
    return false;
  }

  // The tokens between the parentheses that are in no further brackets.
  template <class Predicate>
  bool AnyOutsideBrackets(size_t open, Predicate predicate) const {
    for (size_t i = open + 1; i < tokens_[open].close; ++i) {
      if (predicate(i)) {
        return true;
      }
      if (IsAnyOf(i, "([{")) {
        i = tokens_[i].close;
      }
    }
    return false;
  }

  bool IsRedundant(size_t open) const {
    auto close = tokens_[open].close;
    auto next = close + 1;
    if (close == open + 1 || next >= tokens_.size() ||
        AnyOutsideBrackets(open, [&](size_t i) { return Is(i, ','); })) {
      // () or a tuple.
      return false;
    }
    auto prev = open - 1;
    if (tokens_[prev].is_word) {
      auto word = Text(prev);
      if (word == "return" || word == "break") {
        return IsAnyOf(next, ";,)}");
      }
      if (word == "if" || word == "while" || word == "match" || word == "in") {
        return Is(next, '{') && !AnyOutsideBrackets(open, [&](size_t i) {
                 // It may be a struct literal, S {…}, which can't be here.
                 return Is(i, '{') && i > open + 1 &&
                        (Is(i - 1, '>') ||
                         (tokens_[i - 1].is_word && Text(i - 1) != "unsafe"));
               });
      }
      return false;
    }
    if (IsAnyOf(prev, "([,")) {
      return IsAnyOf(next, ",)];");
    }
    if (IsAssignment(prev)) {
      return IsAnyOf(next, ";,)}");
    }
    if (Is(prev, ';') && Is(next, ']')) {
      // The length of an array.
      return true;
    }
    bool is_match_arm = Is(prev, '>') && IsJoined(prev) && Is(prev - 1, '=');
    if (IsAnyOf(prev, "{;") || is_match_arm) {
      return IsAnyOf(next, is_match_arm ? ",}" : ";}") &&
             !EndsWithFirstBlock(open);
    }
    return false;
  }

  std::string code_;
  std::vector<Token> tokens_;
};
} // namespace

std::string RemoveRedundantParens(std::string code) {
  return ParenRemover(std::move(code)).Run();
}
} // namespace cpp2rust
