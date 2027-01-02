// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include <type_traits>

namespace cpp2rust_requirements {

// [class.conv.fct], [dcl.init.general]/16.6.3
namespace ConversionFunction {
// [refwrap.const]: a std::reference_wrapper is made from an lvalue, and is a
// pointer, like those that a class may be converted to.
template <class Self, class To> struct converted {
  typedef Self &&type;
};
template <class Self, class T>
struct converted<Self, std::reference_wrapper<T>> {
  typedef Self &type;
};

template <class Self, class To>
auto convert(Self &&from) -> decltype(void(
    static_cast<To>(static_cast<typename converted<Self, To>::type>(from)))) {
  To t(static_cast<typename converted<Self, To>::type>(from));
}
} // namespace ConversionFunction

} // namespace cpp2rust_requirements
