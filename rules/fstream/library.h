// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The members of the file streams that take a std::filesystem::path; see
// rules/algorithm/library.h.
#include <fstream>
#include <ios>
#include <type_traits>

template <class C, class T, class Path,
          class = decltype(std::declval<const Path &>().native())>
std::basic_ifstream<C, T>
basic_ifstream_construct(const Path &path,
                         std::ios_base::openmode mode = std::ios_base::in) {
  return std::basic_ifstream<C, T>(path.c_str(), mode);
}
template <class C, class T, class Path,
          class = decltype(std::declval<const Path &>().native())>
void basic_ifstream_open(std::basic_ifstream<C, T> &stream, const Path &path,
                         std::ios_base::openmode mode = std::ios_base::in) {
  stream.open(path.c_str(), mode);
}

template <class C, class T, class Path,
          class = decltype(std::declval<const Path &>().native())>
std::basic_ofstream<C, T>
basic_ofstream_construct(const Path &path,
                         std::ios_base::openmode mode = std::ios_base::out) {
  return std::basic_ofstream<C, T>(path.c_str(), mode);
}
template <class C, class T, class Path,
          class = decltype(std::declval<const Path &>().native())>
void basic_ofstream_open(std::basic_ofstream<C, T> &stream, const Path &path,
                         std::ios_base::openmode mode = std::ios_base::out) {
  stream.open(path.c_str(), mode);
}

template <class C, class T, class Path,
          class = decltype(std::declval<const Path &>().native())>
std::basic_fstream<C, T>
basic_fstream_construct(const Path &path,
                        std::ios_base::openmode mode = std::ios_base::in |
                                                       std::ios_base::out) {
  return std::basic_fstream<C, T>(path.c_str(), mode);
}
template <class C, class T, class Path,
          class = decltype(std::declval<const Path &>().native())>
void basic_fstream_open(std::basic_fstream<C, T> &stream, const Path &path,
                        std::ios_base::openmode mode = std::ios_base::in |
                                                       std::ios_base::out) {
  stream.open(path.c_str(), mode);
}
