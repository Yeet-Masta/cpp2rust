// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <iostream>

std::ostream f33(std::streambuf *a0) { return std::ostream(a0); }

std::istream f34(std::streambuf *a0) { return std::istream(a0); }

std::iostream f35(std::streambuf *a0) { return std::iostream(a0); }
