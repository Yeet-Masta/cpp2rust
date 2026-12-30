// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <string>

bool f31(const std::string &a, const char *b) { return a != b; }

bool f77(const std::string &a, const std::string &b) { return a != b; }

bool f78(const std::string &a, const std::string &b) { return a < b; }

bool f79(const std::string &a, const std::string &b) { return a > b; }

bool f80(const std::string &a, const std::string &b) { return a <= b; }

bool f81(const std::string &a, const std::string &b) { return a >= b; }
