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

#include "converter/rust_tokens.h"

namespace cpp2rust {
namespace {
class ParenRemover {
public:
  explicit ParenRemover(std::string code)
      : code_(std::move(code)), tokens_(Tokenize(code_)) {}

  std::string Run() && {
    if (!MatchBrackets(code_, tokens_)) {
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
