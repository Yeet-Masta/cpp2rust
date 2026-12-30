// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// See rules/algorithm/library.h.
#include <istream>
#include <ostream>

// The manipulators of the program, as those of the standard have rules.
template <class C, class T>
std::basic_ostream<C, T> &basic_ostream_operator_LessLess(
    std::basic_ostream<C, T> &self,
    std::basic_ostream<C, T> &(*f)(std::basic_ostream<C, T> &)) {
  return f(self);
}

template <class C, class T>
std::basic_istream<C, T> &basic_istream_operator_GreaterGreater(
    std::basic_istream<C, T> &self,
    std::basic_istream<C, T> &(*f)(std::basic_istream<C, T> &)) {
  return f(self);
}

#ifdef __cpp_lib_print
template <class = void>
void vprint_unicode(std::ostream &stream, std::string_view format,
                    std::format_args args) {
  std::string text = std::vformat(format, args);
  stream.write(text.data(), text.size());
}
template <class = void>
void vprint_nonunicode(std::ostream &stream, std::string_view format,
                       std::format_args args) {
  std::string text = std::vformat(format, args);
  stream.write(text.data(), text.size());
}
template <class... Args>
void print(std::ostream &stream, std::format_string<Args...> format,
           Args &&...args) {
  std::string text = std::vformat(format.get(), std::make_format_args(args...));
  stream.write(text.data(), text.size());
}
template <class... Args>
void println(std::ostream &stream, std::format_string<Args...> format,
             Args &&...args) {
  std::string text = std::vformat(format.get(), std::make_format_args(args...));
  text.push_back('\n');
  stream.write(text.data(), text.size());
}
template <class = void> void println(std::ostream &stream) { stream.put('\n'); }
#endif
