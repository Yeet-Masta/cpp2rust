// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <any>
#include <exception>
#include <optional>
#include <variant>

int f8() { return std::uncaught_exceptions(); }

void f27() { return std::__throw_bad_optional_access(); }

void f28() { return std::__throw_bad_variant_access(); }

void f29() { return std::__throw_bad_any_cast(); }
