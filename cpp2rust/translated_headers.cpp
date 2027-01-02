// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "translated_headers.h"

#include <clang/Basic/SourceManager.h>
#include <llvm/ADT/STLExtras.h>
#include <llvm/ADT/StringRef.h>

#include <format>
#include <string>

namespace cpp2rust {
namespace {
constexpr llvm::StringLiteral kHeaders[] = {
    "ranges",
    "ratio",
    "text_encoding",
    "bits/max_size_type.h",
    "bits/range_access.h",
    "bits/ranges_algo.h",
    "bits/ranges_algobase.h",
    "bits/ranges_base.h",
    "bits/ranges_cmp.h",
    "bits/ranges_uninitialized.h",
    "bits/ranges_util.h",
    "bits/uses_allocator_args.h",
    "experimental/any",
    "experimental/array",
    "experimental/functional",
    "experimental/optional",
    "experimental/propagate_const",
    "experimental/scope",
};
// The part of a header from lines to another one, which is translated. Both
// lines are in namespace std.
struct Part {
  llvm::StringLiteral header;
  llvm::StringLiteral begin;
  llvm::StringLiteral end;
};
constexpr Part kParts[] = {
    {"bits/iterator_concepts.h", "  struct default_sentinel_t { };",
     "#if __cpp_lib_concepts"},
    {"bits/iterator_concepts.h",
     "  namespace ranges\n  {\n    /// @cond undocumented\n    namespace "
     "__imove",
     "  template<"},
    {"bits/iterator_concepts.h",
     "namespace ranges\n{\n  /// @cond undocumented\n  namespace __iswap",
     "  /// [alg.req.ind.swap], concept `indirectly_swappable`"},
    {"bits/iterator_concepts.h", "  struct unreachable_sentinel_t",
     "  // This is the namespace for [range.access] CPOs."},
    {"bits/stl_algobase.h",
     "  template<typename _Tp, typename _Up>\n    _GLIBCXX14_CONSTEXPR\n    "
     "inline int\n    __memcmp",
     "#if __cplusplus < 201103L"},
    {"bits/stl_construct.h",
     "  template<typename _Tp, typename... _Args>\n    constexpr auto",
     "#endif // C++20"},
    {"bits/stl_pair.h", "  struct piecewise_construct_t {",
     "  /// @cond undocumented"},
    {"bits/ptr_traits.h", "  // Define pointer_traits<P>::pointer_to.",
     "  template<typename _Ptr, typename _Elt>\n    struct __ptr_traits_impl"},
    {"bits/utility.h", "  struct in_place_t {", "  template<typename>"},
    {"utility", "#ifdef __cpp_lib_integer_comparison_functions // C++ >= 20",
     "#endif // __cpp_lib_integer_comparison_functions"},
    {"bits/uses_allocator.h", "  struct allocator_arg_t {",
     "  template<typename _Tp, typename _Alloc, typename = __void_t<>>"},
    {"compare", "  struct compare_three_way\n", "  /// @cond undocumented"},
    {"compare", "  namespace __compare\n", "  /// @cond undocumented"},
    {"concepts",
     "  namespace ranges\n  {\n    /// @cond undocumented\n    namespace "
     "__swap",
     "  template<"},
    {"bits/stl_iterator.h", "  // [iterators.common] Common iterators",
     "#endif // C++20"},
    {"memory", "enum class pointer_safety {", "_GLIBCXX_END_NAMESPACE_VERSION"},
};
// What is written in another way in a header that is translated whole.
struct Replacement {
  llvm::StringLiteral header;
  llvm::StringLiteral from;
  llvm::StringLiteral to;
};
constexpr Replacement kReplacements[] = {
    // The algorithms don't use the pointer of an iterator of a vector, which
    // may point past its elements.
    {"bits/ranges_algobase.h", "_Container>> = true;", "_Container>> = false;"},
    {"text_encoding", "#include <bits/unicode.h> ",
     "#include <bits/cpp2rust_encodings.h> "},
    {"text_encoding", "__unicode::__charset_alias_match",
     "std::__cpp2rust_same_encoding"},
    // The library has these.
    {"text_encoding", "    environment();",
     "    environment() { return "
     "text_encoding(std::__cpp2rust_environment_encoding()); }"},
    {"text_encoding", "    _M_is_environment() const;",
     "    _M_is_environment() const { return *this == environment(); }"},
};
constexpr llvm::StringLiteral kDirectory = "/include/c++/";
constexpr llvm::StringLiteral kSystemHeader = "#pragma GCC system_header";

// Says whether what follows a position of the header, where a line begins, is a
// part of the system. A part of namespace std has a declaration of its own, as
// that of the system isn't translated.
void MarkLine(std::string &text, size_t pos, const std::string &name,
              bool is_system, bool in_std) {
  auto line = llvm::StringRef(text).take_front(pos).count('\n') + 1;
  auto marker = std::format("# {} \"{}\"{}\n", in_std ? line - 1 : line, name,
                            is_system ? " 3" : "");
  text.insert(pos, in_std ? "}\n" + marker + "namespace std {\n" : marker);
}
} // namespace

void TranslatedHeaders::InclusionDirective(
    clang::SourceLocation, const clang::Token &, llvm::StringRef file_name,
    bool, clang::CharSourceRange, clang::OptionalFileEntryRef file,
    llvm::StringRef, llvm::StringRef, const clang::Module *, bool,
    clang::SrcMgr::CharacteristicKind) {
  if (!file || !Contains(file->getName()) ||
      src_mgr_.isFileOverridden(&file->getFileEntry())) {
    return;
  }
  bool whole = llvm::is_contained(kHeaders, file_name);
  if (!whole && llvm::none_of(kParts, [&](const Part &part) {
        return part.header == file_name;
      })) {
    return;
  }
  auto buffer = src_mgr_.getMemoryBufferForFileOrNone(*file);
  if (!buffer) {
    return;
  }
  auto text = buffer->getBuffer().str();
  auto name = file->getName().str();
  if (whole) {
    if (auto pos = text.find(kSystemHeader.str()); pos != std::string::npos) {
      text.replace(pos, kSystemHeader.size(), "");
    }
    for (const auto &replacement : kReplacements) {
      if (replacement.header != file_name) {
        continue;
      }
      if (auto pos = text.find(replacement.from.str());
          pos != std::string::npos) {
        text.replace(pos, replacement.from.size(), replacement.to.str());
      }
    }
    MarkLine(text, 0, name, /*is_system=*/false, /*in_std=*/false);
  }
  // From the last one, so that the lines before a part are those of the header.
  for (const auto &part : llvm::reverse(kParts)) {
    if (part.header != file_name) {
      continue;
    }
    auto begin = text.find("\n" + part.begin.str());
    auto end = begin == std::string::npos
                   ? begin
                   : text.find("\n" + part.end.str(), begin);
    if (end == std::string::npos) {
      continue;
    }
    MarkLine(text, end + 1, name, /*is_system=*/true, /*in_std=*/true);
    MarkLine(text, begin + 1, name, /*is_system=*/false, /*in_std=*/true);
  }
  src_mgr_.overrideFileContents(
      *file, llvm::MemoryBuffer::getMemBufferCopy(text, file->getName()));
}

bool TranslatedHeaders::Contains(llvm::StringRef path) {
  return path.contains(kDirectory);
}
} // namespace cpp2rust
