// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <clang/Sema/Sema.h>

namespace cpp2rust {
// Gives a body to the implicit destructors of the base classes with virtual
// methods that the destructors of their members may call, which don't call
// those of the derived classes, as these are destroyed already.
void WriteDestructorsOfBases(clang::Sema &sema);
} // namespace cpp2rust
