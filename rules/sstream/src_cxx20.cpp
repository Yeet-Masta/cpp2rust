// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <sstream>
#include <string>
#include <utility>

std::ostringstream f16(std::string &&a0, std::ios_base::openmode a1) {
  return std::ostringstream(std::move(a0), a1);
}

void f19(std::ostringstream &a0, std::string &&a1) {
  return a0.str(std::move(a1));
}

std::istringstream f17(std::string &&a0, std::ios_base::openmode a1) {
  return std::istringstream(std::move(a0), a1);
}

void f20(std::istringstream &a0, std::string &&a1) {
  return a0.str(std::move(a1));
}

std::stringstream f18(std::string &&a0, std::ios_base::openmode a1) {
  return std::stringstream(std::move(a0), a1);
}

void f21(std::stringstream &a0, std::string &&a1) {
  return a0.str(std::move(a1));
}
