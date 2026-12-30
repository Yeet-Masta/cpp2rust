// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <memory>

template <typename T1> T1 *f1(T1 &a0) { return std::addressof(a0); }

template <typename T1> T1 *f2(T1 &a0) { return std::__addressof(a0); }
