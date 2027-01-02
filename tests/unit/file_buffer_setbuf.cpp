// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Buffers of the program, characters that are put back, and errors of streams.
#include <cstdio>
#include <fstream>
#include <iostream>
#include <sstream>
#include <string>
int main() {
  char buf[64] = {};
  {
    std::filebuf f;
    f.pubsetbuf(buf, 64);
    f.open("e4.txt", std::ios::out);
    f.sputn("hello world\nsecond", 18);
    std::cout << std::string(buf, 5) << '\n';
  }
  std::filebuf f;
  f.open("e4.txt", std::ios::in);
  f.sbumpc();
  f.sbumpc();
  std::cout << f.sputbackc('a') << f.sputbackc('b') << '\n';
  std::cout << (char)f.sbumpc() << f.in_avail() << '\n';
  f.close();
  std::stringbuf sb;
  char own[32];
  sb.pubsetbuf(own, 32);
  sb.sputn("abc", 3);
  std::cout << own[0] << own[1] << own[2] << sb.str().size() << '\n';
  std::ifstream dir(".");
  int x;
  dir >> x;
  std::cout << dir.bad() << dir.fail() << '\n';
  std::istringstream in("1e999 7");
  float v;
  in >> v;
  std::cout << in.fail() << (v > 3e38f) << '\n';
  in.clear();
  std::getline(in, *new std::string);
  std::cout << in.eof() << in.tellg() << in.fail() << '\n';
  std::ofstream bad("e4.txt", std::ios::in | std::ios::trunc);
  std::cout << bad.is_open() << '\n';
  const char *null = nullptr;
  std::ostringstream o;
  o << null;
  std::cout << o.bad() << '\n';
  char line[4] = "xyz";
  in.clear();
  in.seekg(0);
  in.getline(line, 0);
  std::cout << line << in.fail() << '\n';
  std::remove("e4.txt");
}
