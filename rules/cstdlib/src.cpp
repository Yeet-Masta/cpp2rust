// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdlib>

ldiv_t f65(long a0, long a1) { return std::div(a0, a1); }

lldiv_t f66(long long a0, long long a1) { return std::div(a0, a1); }
