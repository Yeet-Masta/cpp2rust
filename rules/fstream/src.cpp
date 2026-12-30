// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

using t1 = std::basic_ifstream<char>;
using t2 = std::basic_ofstream<char>;
using t3 = std::basic_fstream<char>;

using t4 = std::istreambuf_iterator<char>;
using t5 = std::basic_streambuf<char>;
using t6 = std::basic_filebuf<char>;
std::ifstream f1() { return std::ifstream(); }

std::ifstream f2(const char *a0, std::ios_base::openmode a1) {
  return std::ifstream(a0, a1);
}

std::ifstream f3(const std::string &a0, std::ios_base::openmode a1) {
  return std::ifstream(a0, a1);
}

std::ifstream f4(std::ifstream &&a0) { return std::ifstream(std::move(a0)); }

void f5(std::ifstream &a0, const char *a1, std::ios_base::openmode a2) {
  return a0.open(a1, a2);
}

void f6(std::ifstream &a0, const std::string &a1, std::ios_base::openmode a2) {
  return a0.open(a1, a2);
}

void f7(std::ifstream &a0) { return a0.close(); }

bool f8(const std::ifstream &a0) { return a0.is_open(); }

std::ofstream f9() { return std::ofstream(); }

std::ofstream f10(const char *a0, std::ios_base::openmode a1) {
  return std::ofstream(a0, a1);
}

std::ofstream f11(const std::string &a0, std::ios_base::openmode a1) {
  return std::ofstream(a0, a1);
}

std::ofstream f12(std::ofstream &&a0) { return std::ofstream(std::move(a0)); }

void f13(std::ofstream &a0, const char *a1, std::ios_base::openmode a2) {
  return a0.open(a1, a2);
}

void f14(std::ofstream &a0, const std::string &a1, std::ios_base::openmode a2) {
  return a0.open(a1, a2);
}

void f15(std::ofstream &a0) { return a0.close(); }

bool f16(const std::ofstream &a0) { return a0.is_open(); }

std::fstream f17() { return std::fstream(); }

std::fstream f18(const char *a0, std::ios_base::openmode a1) {
  return std::fstream(a0, a1);
}

std::fstream f19(const std::string &a0, std::ios_base::openmode a1) {
  return std::fstream(a0, a1);
}

std::fstream f20(std::fstream &&a0) { return std::fstream(std::move(a0)); }

void f21(std::fstream &a0, const char *a1, std::ios_base::openmode a2) {
  return a0.open(a1, a2);
}

void f22(std::fstream &a0, const std::string &a1, std::ios_base::openmode a2) {
  return a0.open(a1, a2);
}

void f23(std::fstream &a0) { return a0.close(); }

bool f24(const std::fstream &a0) { return a0.is_open(); }

bool f25(std::ifstream &a0) { return a0.is_open(); }

bool f26(std::ofstream &a0) { return a0.is_open(); }

bool f27(std::fstream &a0) { return a0.is_open(); }

std::filebuf *f28(const std::ifstream &a0) { return a0.rdbuf(); }

std::istreambuf_iterator<char> f29(std::streambuf *a0) {
  return std::istreambuf_iterator<char>(a0);
}

std::istreambuf_iterator<char> f30(std::istream &a0) {
  return std::istreambuf_iterator<char>(a0);
}

std::istreambuf_iterator<char> f31() {
  return std::istreambuf_iterator<char>();
}

std::istreambuf_iterator<char> f32(const std::istreambuf_iterator<char> &a0) {
  return std::istreambuf_iterator<char>(a0);
}
