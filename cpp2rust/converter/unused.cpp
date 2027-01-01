// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "converter/unused.h"

#include <llvm/ADT/ArrayRef.h>
#include <llvm/ADT/DenseMap.h>
#include <llvm/ADT/DenseSet.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringRef.h>

#include <algorithm>
#include <cstddef>
#include <initializer_list>
#include <utility>
#include <vector>

#include "converter/rust_tokens.h"

namespace cpp2rust {
namespace {
// The names are resolved without types, so an item may be kept for a use of
// another one that has its name.
class UnusedRemover {
public:
  explicit UnusedRemover(std::string code)
      : code_(std::move(code)), tokens_(Tokenize(code_)) {}

  std::string Run() && {
    if (!MatchBrackets(code_, tokens_)) {
      return std::move(code_);
    }
    for (size_t i = 0; i < tokens_.size();) {
      i = ParseItem(i);
    }
    auto main = items_by_name_.find("main");
    if (main == items_by_name_.end()) {
      return std::move(code_);
    }
    ParseImplHeaders();
    for (size_t i = 0; i < items_.size(); ++i) {
      if (items_[i].is_root) {
        Keep(i);
      }
    }
    UseName("main");
    while (!pending_.empty()) {
      auto item = pending_.back();
      pending_.pop_back();
      FindUses(items_[item]);
    }
    return Print();
  }

private:
  // The tokens from first to last, without the one after it.
  struct Item {
    size_t first;
    size_t last;
    // The class that this is a member of, or that `Self` is.
    llvm::StringRef owner = {};
    // The items of an inherent impl, which are its members, start here.
    size_t first_member = 0;
    size_t last_member = 0;
    bool is_inherent_impl = false;
    bool is_trait_impl = false;
    bool is_member = false;
    bool is_root = false;
    bool is_kept = false;
    // The names in the header of an impl that aren't used yet.
    unsigned unused_names = 0;
  };

  llvm::StringRef Text(size_t i) const {
    return i < tokens_.size()
               ? llvm::StringRef(code_).slice(tokens_[i].begin, tokens_[i].end)
               : llvm::StringRef();
  }

  bool Is(size_t i, llvm::StringRef text) const { return Text(i) == text; }

  bool IsPathSeparator(size_t i) const { return Is(i, ":") && Is(i + 1, ":"); }

  // Whether r# starts at token i.
  bool IsRawPrefix(size_t i) const { return Is(i, "r") && Is(i + 1, "#"); }

  size_t SkipRawPrefix(size_t i) const { return IsRawPrefix(i) ? i + 2 : i; }

  size_t SkipAttributes(size_t i) const {
    while (Is(i, "#")) {
      i += Is(i + 1, "!") ? 2 : 1;
      i = tokens_[i].close + 1;
    }
    return i;
  }

  // The token after the keywords before the one that tells what the item is.
  size_t SkipQualifiers(size_t i) const {
    while (true) {
      if (Is(i, "pub")) {
        ++i;
        if (Is(i, "(")) {
          i = tokens_[i].close + 1;
        }
      } else if (Is(i, "unsafe") || Is(i, "async") ||
                 (Is(i, "const") && (Is(i + 1, "fn") || Is(i + 1, "unsafe") ||
                                     Is(i + 1, "extern")))) {
        ++i;
      } else if (Is(i, "extern") && !Is(i + 1, "crate") && !Is(i + 1, "{") &&
                 !Is(i + 2, "{")) {
        i += Text(i + 1).starts_with("\"") ? 2 : 1;
      } else {
        return i;
      }
    }
  }

  // The token after the item, whose keyword is at i.
  size_t SkipItem(size_t i) const {
    bool ends_with_braces = llvm::is_contained(
        {"fn", "struct", "union", "enum", "trait", "impl", "mod", "extern"},
        Text(i));
    for (; i < tokens_.size(); ++i) {
      if (Is(i, ";")) {
        return i + 1;
      }
      if (!tokens_[i].close) {
        continue;
      }
      // The braces of a macro too.
      bool ends = Is(i, "{") && (ends_with_braces || Is(i - 1, "!"));
      i = tokens_[i].close;
      if (ends) {
        return i + 1;
      }
    }
    return i;
  }

  static bool IsNamedItem(llvm::StringRef keyword) {
    return llvm::is_contained(
        {"fn", "struct", "union", "enum", "trait", "type", "static", "const"},
        keyword);
  }

  // The name that the item whose keyword is at i declares.
  llvm::StringRef GetName(size_t i) const {
    return Text(SkipRawPrefix(Is(i + 1, "mut") ? i + 2 : i + 1));
  }

  // Parses the item at the token, and returns the one after it.
  size_t ParseItem(size_t first) {
    size_t keyword = SkipQualifiers(SkipAttributes(first));
    Item item{.first = first, .last = SkipItem(keyword)};
    if (item.last == first) {
      // Not an item.
      return first + 1;
    }
    auto index = items_.size();
    items_.push_back(item);
    for (size_t i = first; i < keyword; ++i) {
      if (llvm::is_contained({"no_mangle", "export_name", "link_section",
                              "used", "global_allocator"},
                             Text(i))) {
        items_[index].is_root = true;
      }
    }
    if (Is(keyword, "impl")) {
      impls_.push_back(index);
      return item.last;
    }
    std::vector<llvm::StringRef> names;
    if (IsNamedItem(Text(keyword))) {
      auto name = GetName(keyword);
      if (llvm::is_contained({"struct", "union", "enum"}, Text(keyword))) {
        classes_.insert(name);
      }
      if (name != "_") {
        names.push_back(name);
      }
    } else if (auto group = FindMacroArguments(keyword, item.last)) {
      // The items in a macro such as thread_local!.
      for (size_t i = group + 1; i < tokens_[group].close; ++i) {
        if (tokens_[i].close) {
          i = tokens_[i].close;
        } else if (IsNamedItem(Text(i)) && tokens_[i + 1].is_word) {
          names.push_back(GetName(i));
        }
      }
    }
    if (names.empty()) {
      items_[index].is_root = true;
    }
    for (auto name : names) {
      items_by_name_[name].push_back(index);
    }
    return item.last;
  }

  // The bracket of the arguments of the macro call at i, or 0.
  size_t FindMacroArguments(size_t i, size_t end) const {
    while (i + 1 < end && (tokens_[i].is_word || Is(i, ":"))) {
      ++i;
    }
    return Is(i, "!") && tokens_[i + 1].close ? i + 1 : 0;
  }

  bool IsKnown(llvm::StringRef name) const {
    return items_by_name_.contains(name);
  }

  void ParseImplHeaders() {
    for (auto index : impls_) {
      size_t keyword = SkipQualifiers(SkipAttributes(items_[index].first));
      size_t body = keyword;
      size_t type = keyword + 1;
      llvm::DenseSet<llvm::StringRef> names;
      for (; body < items_[index].last && !Is(body, "{"); ++body) {
        if (Is(body, "for") && !Is(body + 1, "<")) {
          type = body + 1;
          items_[index].is_trait_impl = true;
        }
        // rustc infers the marker, which nothing else names.
        if (IsKnown(Text(body)) && Text(body) != "OrphanRuleMarker" &&
            names.insert(Text(body)).second) {
          impls_by_name_[Text(body)].push_back(index);
        }
      }
      items_[index].unused_names = names.size();
      if (auto name = Text(SkipRawPrefix(type)); IsKnown(name)) {
        items_[index].owner = name;
      }
      if (items_[index].is_trait_impl || items_[index].owner.empty()) {
        items_[index].is_trait_impl = true;
        items_[index].is_root |= names.empty();
        continue;
      }
      items_[index].is_inherent_impl = true;
      ParseMembers(index, body);
    }
  }

  void ParseMembers(size_t impl, size_t body) {
    items_[impl].first_member = items_.size();
    auto owner = items_[impl].owner;
    for (size_t i = body + 1; i < tokens_[body].close;) {
      size_t keyword = SkipQualifiers(SkipAttributes(i));
      Item member{.first = i,
                  .last = SkipItem(keyword),
                  .owner = owner,
                  .is_member = true};
      i = member.last;
      // Derives and macros call some of them.
      auto name =
          Is(keyword, "fn") || Is(keyword, "const") ? GetName(keyword) : "";
      if (name == "construct" || name == "delete_virtual") {
        name = "";
      }
      members_by_owner_[owner].push_back({name, items_.size()});
      if (!name.empty()) {
        members_by_name_[name].push_back(items_.size());
      }
      items_.push_back(member);
    }
    items_[impl].last_member = items_.size();
  }

  void Keep(size_t item) {
    if (!std::exchange(items_[item].is_kept, true)) {
      pending_.push_back(item);
    }
  }

  void UseName(llvm::StringRef name) {
    auto items = items_by_name_.find(name);
    if (items == items_by_name_.end() || !used_names_.insert(name).second) {
      return;
    }
    for (auto item : items->second) {
      Keep(item);
    }
    for (auto impl : impls_by_name_.lookup(name)) {
      if (--items_[impl].unused_names == 0 && items_[impl].is_trait_impl) {
        Keep(impl);
      }
    }
    for (auto [member, item] : members_by_owner_.lookup(name)) {
      if (member.empty() || used_members_.contains(member) ||
          used_members_of_.contains({name, member})) {
        Keep(item);
      }
    }
  }

  // A use of a member of an unknown class.
  void UseMember(llvm::StringRef name) {
    auto members = members_by_name_.find(name);
    if (members == members_by_name_.end() ||
        !used_members_.insert(name).second) {
      return;
    }
    for (auto item : members->second) {
      if (used_names_.contains(items_[item].owner)) {
        Keep(item);
      }
    }
  }

  void UseMemberOf(llvm::StringRef owner, llvm::StringRef name) {
    if (!members_by_name_.contains(name) ||
        !used_members_of_.insert({owner, name}).second ||
        !used_names_.contains(owner)) {
      return;
    }
    for (auto [member, item] : members_by_owner_.lookup(owner)) {
      if (member == name) {
        Keep(item);
      }
    }
  }

  void FindUses(const Item &item) {
    size_t attributes_end = item.first;
    for (size_t i = item.first; i < item.last; ++i) {
      if (Is(i, "#") && Is(i + 1, "[")) {
        attributes_end = std::max(attributes_end, tokens_[i + 1].close);
      }
      if (!tokens_[i].is_word) {
        continue;
      }
      auto name = Text(i);
      size_t start = i >= 2 && IsRawPrefix(i - 2) ? i - 2 : i;
      if (start >= 3 && IsPathSeparator(start - 2)) {
        auto owner = Text(start - 3);
        if (owner == "Self" && !item.owner.empty()) {
          owner = item.owner;
        }
        if (classes_.contains(owner)) {
          UseMemberOf(owner, name);
        } else {
          UseMember(name);
        }
        if (owner == "crate" || owner == "self" || owner == "super") {
          UseName(name);
        }
        continue;
      }
      if (start >= 1 && Is(start - 1, ".")) {
        if (Is(i + 1, "(") || IsPathSeparator(i + 1)) {
          UseMember(name);
        }
        continue;
      }
      UseName(name);
      if (i < attributes_end) {
        UseMember(name);
      }
    }
  }

  // Appends the code from position `printed` to the item, unless it is unused.
  void PrintUpTo(const Item &item, std::string &out, size_t &printed) const {
    if (item.is_kept) {
      return;
    }
    // With the comments before the item.
    size_t begin = item.first == 0 ? 0 : tokens_[item.first - 1].end;
    out.append(code_, printed, begin - printed);
    printed = tokens_[item.last - 1].end;
  }

  std::string Print() {
    std::string out;
    size_t printed = 0;
    for (auto &item : items_) {
      if (item.is_member) {
        // The members are after the other items.
        break;
      }
      if (!item.is_inherent_impl) {
        PrintUpTo(item, out, printed);
        continue;
      }
      auto members = llvm::ArrayRef(items_).slice(
          item.first_member, item.last_member - item.first_member);
      item.is_kept = llvm::any_of(
          members, [](const Item &member) { return member.is_kept; });
      PrintUpTo(item, out, printed);
      if (item.is_kept) {
        for (const auto &member : members) {
          PrintUpTo(member, out, printed);
        }
      }
    }
    out.append(code_, printed);
    return out;
  }

  std::string code_;
  std::vector<Token> tokens_;
  // The items, in order, and then the members of the inherent impls.
  std::vector<Item> items_;
  // The impls.
  std::vector<size_t> impls_;
  llvm::DenseMap<llvm::StringRef, std::vector<size_t>> items_by_name_;
  llvm::DenseMap<llvm::StringRef, std::vector<size_t>> impls_by_name_;
  llvm::DenseMap<llvm::StringRef, std::vector<size_t>> members_by_name_;
  // The name, if it can be unused, and item of each member of a class.
  llvm::DenseMap<llvm::StringRef,
                 std::vector<std::pair<llvm::StringRef, size_t>>>
      members_by_owner_;
  llvm::DenseSet<llvm::StringRef> classes_;
  llvm::DenseSet<llvm::StringRef> used_names_;
  llvm::DenseSet<llvm::StringRef> used_members_;
  llvm::DenseSet<std::pair<llvm::StringRef, llvm::StringRef>> used_members_of_;
  // The items that are kept whose uses are still to be found.
  std::vector<size_t> pending_;
};
} // namespace

std::string RemoveUnused(std::string code) {
  return UnusedRemover(std::move(code)).Run();
}
} // namespace cpp2rust
