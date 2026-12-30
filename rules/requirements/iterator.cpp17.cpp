// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

#include "concepts.cpp"
#include "expr.compound.cpp"

namespace cpp2rust_concepts {

// [iterator.iterators]
namespace CppIterator {
template <class Self, class T> void check(Self &a) {
  return CopyConstructible::check<Self>(a),
         cpp2rust_requirements::Swappable::swap<Self>(a, a),
         (void)cpp2rust_requirements::Indirection::indirection<Self,
                                                               const Self &>(a),
         (void)cpp2rust_requirements::PrefixIncrement::prefix_increment<Self,
                                                                        Self &>(
             a),
         (void)cpp2rust_requirements::PostfixIncrement::postfix_increment<
             Self, Self &>(a);
}
} // namespace CppIterator

// [input.iterators]
namespace CppInputIterator {
template <class Self, class T> void check(Self &a) {
  return CppIterator::check<Self, T>(a), EqualityComparable::check<Self>(a);
}
} // namespace CppInputIterator

// [output.iterators]
namespace CppOutputIterator {
template <class Self, class T> void check(Self &a) {
  return CppIterator::check<Self, T>(a);
}
} // namespace CppOutputIterator

// [forward.iterators]
namespace CppForwardIterator {
template <class Self, class T> void check(Self &a) {
  return CppInputIterator::check<Self, T>(a),
         DefaultConstructible::check<Self>();
}
} // namespace CppForwardIterator

// [bidirectional.iterators]
namespace CppBidirectionalIterator {
template <class Self, class T> void check(Self &a) {
  return CppForwardIterator::check<Self, T>(a),
         (void)cpp2rust_requirements::PrefixDecrement::prefix_decrement<Self,
                                                                        Self &>(
             a),
         (void)cpp2rust_requirements::PostfixDecrement::postfix_decrement<
             Self, Self &>(a);
}
} // namespace CppBidirectionalIterator

// [random.access.iterators]
namespace CppRandomAccessIterator {
// The difference type is not a type parameter, as Rust has other names for the
// type that it is an alias of.
template <class Self, class T>
void check(Self &a, typename std::iterator_traits<char *>::difference_type n) {
  return CppBidirectionalIterator::check<Self, T>(a),
         TotallyOrdered::check<Self>(a),
         (void)cpp2rust_requirements::AdditionAssignment::addition_assignment<
             Self, typename std::iterator_traits<char *>::difference_type,
             Self &,
             const typename std::iterator_traits<char *>::difference_type &>(a,
                                                                             n),
         (void)cpp2rust_requirements::SubtractionAssignment::
             subtraction_assignment<
                 Self, typename std::iterator_traits<char *>::difference_type,
                 Self &,
                 const typename std::iterator_traits<char *>::difference_type
                     &>(a, n),
         (void)cpp2rust_requirements::Addition::addition<
             Self, typename std::iterator_traits<char *>::difference_type,
             const Self &,
             const typename std::iterator_traits<char *>::difference_type &>(a,
                                                                             n),
         (void)cpp2rust_requirements::Subtraction::subtraction<
             Self, typename std::iterator_traits<char *>::difference_type,
             const Self &,
             const typename std::iterator_traits<char *>::difference_type &>(a,
                                                                             n),
         (void)cpp2rust_requirements::Subtraction::subtraction<
             Self, Self, const Self &, const Self &>(a, a),
         (void)cpp2rust_requirements::Subscripting::subscripting<
             Self, typename std::iterator_traits<char *>::difference_type,
             const Self &,
             const typename std::iterator_traits<char *>::difference_type &>(a,
                                                                             n);
}
} // namespace CppRandomAccessIterator

} // namespace cpp2rust_concepts
