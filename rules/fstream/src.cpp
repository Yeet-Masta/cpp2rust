// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <fstream>
#include <iostream>
#include <iterator>
#include <string>

using t1 = std::basic_ifstream<char>;
using t2 = std::basic_ofstream<char>;
using t3 = std::basic_fstream<char>;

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

std::filebuf *f29(const std::ofstream &a0) { return a0.rdbuf(); }

std::filebuf *f30(const std::fstream &a0) { return a0.rdbuf(); }

std::streambuf *f31(const std::ios &a0) { return a0.rdbuf(); }

std::streambuf *f32(std::ios &a0, std::streambuf *a1) { return a0.rdbuf(a1); }

int f36(std::streambuf &a0) { return a0.sgetc(); }

int f37(std::streambuf &a0) { return a0.sbumpc(); }

int f38(std::streambuf &a0) { return a0.snextc(); }

int f39(std::streambuf &a0) { return a0.sungetc(); }

int f40(std::streambuf &a0, char a1) { return a0.sputbackc(a1); }

int f41(std::streambuf &a0, char a1) { return a0.sputc(a1); }

std::streamsize f42(std::streambuf &a0, const char *a1, std::streamsize a2) {
  return a0.sputn(a1, a2);
}

std::streamsize f43(std::streambuf &a0, char *a1, std::streamsize a2) {
  return a0.sgetn(a1, a2);
}

int f44(std::streambuf &a0) { return a0.pubsync(); }

std::streamsize f45(std::streambuf &a0) { return a0.in_avail(); }

std::ostream &f46(std::ostream &a0, std::streambuf *a1) { return a0 << a1; }

std::istream &f47(std::istream &a0, std::streambuf *a1) { return a0 >> a1; }

std::ifstream &f50(std::ifstream &a0, std::ifstream &&a1) {
  return a0 = std::move(a1);
}

void f51(std::ifstream &a0, std::ifstream &a1) { return a0.swap(a1); }

void f52(std::ifstream &a0, std::ifstream &a1) { return std::swap(a0, a1); }

std::ofstream &f53(std::ofstream &a0, std::ofstream &&a1) {
  return a0 = std::move(a1);
}

void f54(std::ofstream &a0, std::ofstream &a1) { return a0.swap(a1); }

void f55(std::ofstream &a0, std::ofstream &a1) { return std::swap(a0, a1); }

std::fstream &f56(std::fstream &a0, std::fstream &&a1) {
  return a0 = std::move(a1);
}

void f57(std::fstream &a0, std::fstream &a1) { return a0.swap(a1); }

void f58(std::fstream &a0, std::fstream &a1) { return std::swap(a0, a1); }
