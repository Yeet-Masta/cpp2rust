// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <new>

using t3 = std::destroying_delete_t;

std::destroying_delete_t f15() { return std::destroying_delete_t(); }
