#pragma once

// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <string>
#include <vector>

#include "converter/factory.h"

namespace cpp2rust {

// Both leave out what the program doesn't use if omit_unused is set; see
// converter/unused.h.

std::string TranspileSrc(std::string_view cc_code, Model model,
                         const std::vector<std::string_view> &cxx_flags,
                         const std::string &rules_dir,
                         std::string_view filename, bool omit_unused);
// Translates part of the program only if it turns out to need the headers of
// cpp2rust/streams after that; see converter/stream_library.h.
std::string TranspileDir(std::string_view build_dir, Model model,
                         const std::string &rules_dir, bool omit_unused);

} // namespace cpp2rust
