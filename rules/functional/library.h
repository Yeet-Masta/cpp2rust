// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Functions of <functional> that have no translation rule; see
// rules/algorithm/library.h.
#include <functional>

template <class T> std::reference_wrapper<T> ref(T &object) {
  return std::reference_wrapper<T>(object);
}
template <class T> std::reference_wrapper<const T> cref(const T &object) {
  return std::reference_wrapper<const T>(object);
}
template <class T, class... Args>
auto reference_wrapper_operator_Call(const std::reference_wrapper<T> &wrapper,
                                     Args &&...args)
    -> decltype(std::__invoke(wrapper.get(), std::forward<Args>(args)...)) {
  return std::__invoke(wrapper.get(), std::forward<Args>(args)...);
}

#if __cplusplus >= 201703L
template <class F, class... Args>
constexpr std::invoke_result_t<F, Args...>
invoke(F &&f,
       Args &&...args) noexcept(std::is_nothrow_invocable_v<F, Args...>) {
  return std::__invoke(std::forward<F>(f), std::forward<Args>(args)...);
}
#endif
#if __cplusplus > 202002L
template <class R, class F, class... Args>
constexpr R invoke_r(F &&f, Args &&...args) noexcept(
    std::is_nothrow_invocable_r_v<R, F, Args...>) {
  return std::__invoke_r<R>(std::forward<F>(f), std::forward<Args>(args)...);
}
#endif
