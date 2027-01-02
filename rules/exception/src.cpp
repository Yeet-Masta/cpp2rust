// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <exception>
#include <functional>
#include <stdexcept>
#include <utility>

using t1 = std::exception_ptr;

std::exception_ptr f1() { return std::exception_ptr(); }

std::exception_ptr f2(std::nullptr_t) { return std::exception_ptr(nullptr); }

bool f3(const std::exception_ptr &a0, const std::exception_ptr &a1) {
  return a0 == a1;
}

bool f4(const std::exception_ptr &a0) { return static_cast<bool>(a0); }

std::exception_ptr f5() { return std::current_exception(); }

void f6(std::exception_ptr a0) { return std::rethrow_exception(a0); }

void f7() { return std::terminate(); }

bool f9() { return std::uncaught_exception(); }

std::terminate_handler f10(std::terminate_handler a0) {
  return std::set_terminate(a0);
}

std::terminate_handler f11() { return std::get_terminate(); }

// Exceptions of the library that the program doesn't catch.

void f12(const char *a0) { return std::__throw_logic_error(a0); }

void f13(const char *a0) { return std::__throw_domain_error(a0); }

void f14(const char *a0) { return std::__throw_invalid_argument(a0); }

void f15(const char *a0) { return std::__throw_length_error(a0); }

void f16(const char *a0) { return std::__throw_out_of_range(a0); }

void f17(const char *a0) { return std::__throw_runtime_error(a0); }

void f18(const char *a0) { return std::__throw_range_error(a0); }

void f19(const char *a0) { return std::__throw_overflow_error(a0); }

void f20(const char *a0) { return std::__throw_underflow_error(a0); }

void f21() { return std::__throw_bad_exception(); }

void f22() { return std::__throw_bad_alloc(); }

void f23() { return std::__throw_bad_array_new_length(); }

void f24() { return std::__throw_bad_cast(); }

void f25() { return std::__throw_bad_typeid(); }

void f26() { return std::__throw_bad_function_call(); }

std::exception_ptr f41(std::exception_ptr &&a0) {
  return std::exception_ptr(std::move(a0));
}

std::exception_ptr &f45(std::exception_ptr &a0, std::exception_ptr &&a1) {
  return a0 = std::move(a1);
}
