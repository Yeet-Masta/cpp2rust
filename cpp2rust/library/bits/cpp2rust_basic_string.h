// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// __CPP2RUST_STRING, the string of the characters __CPP2RUST_CHAR; see
// bits/basic_string.h, which includes this once for each type.

// Not a system header, even if one includes it.
# 10 "bits/cpp2rust_basic_string.h"
namespace std {
__CPP2RUST_STRING {
  typedef __CPP2RUST_CHAR C;
#ifdef __CPP2RUST_TRAITS
  typedef __CPP2RUST_TRAITS T;
#endif
#ifdef __CPP2RUST_ALLOCATOR
  typedef __CPP2RUST_ALLOCATOR A;
#endif

  // A position that is an iterator. An integer that is 0 isn't one.
  template <class P>
  using __if_iterator = typename enable_if<is_pointer<P>::value, int>::type;

#if __cplusplus >= 201703L
  template <class V, class R>
  using __if_view =
      enable_if_t<is_convertible_v<const V &, basic_string_view<C, T>> &&
                      !is_convertible_v<const V *, const basic_string *> &&
                      !is_convertible_v<const V &, const C *>,
                  R>;
#endif

public:
  typedef T traits_type;
  typedef C value_type;
  typedef A allocator_type;
  typedef size_t size_type;
  typedef ptrdiff_t difference_type;
  typedef C &reference;
  typedef const C &const_reference;
  typedef C *pointer;
  typedef const C *const_pointer;
  typedef C *iterator;
  typedef const C *const_iterator;
  typedef std::reverse_iterator<iterator> reverse_iterator;
  typedef std::reverse_iterator<const_iterator> const_reverse_iterator;
  static constexpr size_type npos = static_cast<size_type>(-1);

  // [string.cons]
  _GLIBCXX20_CONSTEXPR basic_string() noexcept
      : data_(nullptr), size_(0), capacity_(0), empty_(), allocator_() {}
  _GLIBCXX20_CONSTEXPR explicit basic_string(const A &allocator) noexcept
      : data_(nullptr), size_(0), capacity_(0), empty_(),
        allocator_(allocator) {}
  _GLIBCXX20_CONSTEXPR basic_string(const basic_string &other)
      : basic_string(std::__cpp2rust_copied(other.allocator_)) {
    append(other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR basic_string(basic_string && other) noexcept
      : data_(other.data_), size_(other.size_), capacity_(other.capacity_),
        empty_(), allocator_(other.allocator_) {
    other.__release();
  }
  _GLIBCXX20_CONSTEXPR basic_string(const basic_string &other,
                                    const A &allocator)
      : basic_string(allocator) {
    append(other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR basic_string(basic_string && other, const A &allocator)
      : basic_string(allocator) {
    __take(other);
  }
  _GLIBCXX20_CONSTEXPR basic_string(const basic_string &other, size_type pos,
                                    const A &allocator = A())
      : basic_string(allocator) {
    append(other, pos, npos);
  }
  _GLIBCXX20_CONSTEXPR basic_string(const basic_string &other, size_type pos,
                                    size_type n, const A &allocator = A())
      : basic_string(allocator) {
    append(other, pos, n);
  }
  _GLIBCXX20_CONSTEXPR basic_string(const C *chars, size_type n,
                                    const A &allocator = A())
      : basic_string(allocator) {
    append(chars, n);
  }
  _GLIBCXX20_CONSTEXPR basic_string(const C *chars, const A &allocator = A())
      : basic_string(allocator) {
    append(chars, __length(chars));
  }
#if __cplusplus >= 202302L
  basic_string(nullptr_t) = delete;
#endif
  _GLIBCXX20_CONSTEXPR basic_string(size_type n, C c, const A &allocator = A())
      : basic_string(allocator) {
    append(n, c);
  }
  template <class It, class = _RequireInputIter<It>>
  _GLIBCXX20_CONSTEXPR basic_string(It first, It last, const A &allocator = A())
      : basic_string(allocator) {
    append(first, last);
  }
  _GLIBCXX20_CONSTEXPR basic_string(initializer_list<C> list,
                                    const A &allocator = A())
      : basic_string(allocator) {
    append(list.begin(), list.size());
  }
#if __cplusplus >= 201703L
  template <class V, class = __if_view<V, void>>
  _GLIBCXX20_CONSTEXPR explicit basic_string(const V &chars,
                                             const A &allocator = A())
      : basic_string(allocator) {
    append(chars);
  }
  template <class V, class = __if_view<V, void>>
  _GLIBCXX20_CONSTEXPR basic_string(const V &chars, size_type pos, size_type n,
                                    const A &allocator = A())
      : basic_string(allocator) {
    append(chars, pos, n);
  }
#endif

  _GLIBCXX20_CONSTEXPR ~basic_string() { __deallocate(data_, capacity_); }

  _GLIBCXX20_CONSTEXPR basic_string &operator=(const basic_string &other) {
    if (this != &other) {
      if (std::__cpp2rust_replaces_allocator(allocator_, other.allocator_)) {
        __deallocate(data_, capacity_);
        __release();
      }
      std::__cpp2rust_copy_allocator(allocator_, other.allocator_);
    }
    return assign(other);
  }
  _GLIBCXX20_CONSTEXPR basic_string &operator=(basic_string &&other) noexcept {
    return assign(std::move(other));
  }
  _GLIBCXX20_CONSTEXPR basic_string &operator=(const C *chars) {
    return assign(chars);
  }
  _GLIBCXX20_CONSTEXPR basic_string &operator=(C c) { return assign(1, c); }
  _GLIBCXX20_CONSTEXPR basic_string &operator=(initializer_list<C> list) {
    return assign(list);
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> operator=(const V &chars) {
    return assign(chars);
  }
  _GLIBCXX20_CONSTEXPR operator basic_string_view<C, T>() const noexcept {
    return basic_string_view<C, T>(data(), size_);
  }
#endif

  // [string.iterators]
  _GLIBCXX20_CONSTEXPR iterator begin() noexcept { return __data(); }
  _GLIBCXX20_CONSTEXPR const_iterator begin() const noexcept { return data(); }
  _GLIBCXX20_CONSTEXPR iterator end() noexcept { return __data() + size_; }
  _GLIBCXX20_CONSTEXPR const_iterator end() const noexcept {
    return data() + size_;
  }
  _GLIBCXX20_CONSTEXPR reverse_iterator rbegin() noexcept {
    return reverse_iterator(end());
  }
  _GLIBCXX20_CONSTEXPR const_reverse_iterator rbegin() const noexcept {
    return const_reverse_iterator(end());
  }
  _GLIBCXX20_CONSTEXPR reverse_iterator rend() noexcept {
    return reverse_iterator(begin());
  }
  _GLIBCXX20_CONSTEXPR const_reverse_iterator rend() const noexcept {
    return const_reverse_iterator(begin());
  }
  _GLIBCXX20_CONSTEXPR const_iterator cbegin() const noexcept {
    return begin();
  }
  _GLIBCXX20_CONSTEXPR const_iterator cend() const noexcept { return end(); }
  _GLIBCXX20_CONSTEXPR const_reverse_iterator crbegin() const noexcept {
    return rbegin();
  }
  _GLIBCXX20_CONSTEXPR const_reverse_iterator crend() const noexcept {
    return rend();
  }

  // [string.capacity]
  _GLIBCXX20_CONSTEXPR size_type size() const noexcept { return size_; }
  _GLIBCXX20_CONSTEXPR size_type length() const noexcept { return size_; }
  _GLIBCXX20_CONSTEXPR size_type max_size() const noexcept {
    return npos / 2 / sizeof(C) - 1;
  }
  _GLIBCXX20_CONSTEXPR size_type capacity() const noexcept {
    return capacity_ > __local ? capacity_ : size_type(__local);
  }
  _GLIBCXX_NODISCARD _GLIBCXX20_CONSTEXPR bool empty() const noexcept {
    return size_ == 0;
  }
  _GLIBCXX20_CONSTEXPR void resize(size_type n, C c) {
    if (n > size_) {
      append(n - size_, c);
    } else {
      __set_size(n);
    }
  }
  _GLIBCXX20_CONSTEXPR void resize(size_type n) { resize(n, C()); }
  template <class F>
  _GLIBCXX20_CONSTEXPR void __resize_and_overwrite(size_type n, F f) {
    resize(n);
    __set_size(f(__data(), n));
  }
#if __cplusplus >= 202302L
  template <class F> constexpr void resize_and_overwrite(size_type n, F f) {
    resize(n);
    __set_size(std::move(f)(data(), n));
  }
#endif
  _GLIBCXX20_CONSTEXPR void reserve(size_type n) {
    if (n > capacity_) {
      __reallocate(n);
    }
  }
  _GLIBCXX20_CONSTEXPR void reserve() { shrink_to_fit(); }
  _GLIBCXX20_CONSTEXPR void shrink_to_fit() {
    if (capacity_ > size_) {
      __reallocate(size_);
    }
  }
  _GLIBCXX20_CONSTEXPR void clear() noexcept { __set_size(0); }

  // [string.access]
  _GLIBCXX20_CONSTEXPR C &operator[](size_type pos) { return __data()[pos]; }
  _GLIBCXX20_CONSTEXPR const C &operator[](size_type pos) const noexcept {
    return data()[pos];
  }
  _GLIBCXX20_CONSTEXPR C &at(size_type pos) {
    if (pos >= size_) {
      __throw_out_of_range("basic_string::at");
    }
    return data_[pos];
  }
  _GLIBCXX20_CONSTEXPR const C &at(size_type pos) const {
    if (pos >= size_) {
      __throw_out_of_range("basic_string::at");
    }
    return data_[pos];
  }
  _GLIBCXX20_CONSTEXPR C &front() { return __data()[0]; }
  _GLIBCXX20_CONSTEXPR const C &front() const noexcept { return data()[0]; }
  _GLIBCXX20_CONSTEXPR C &back() { return __data()[size_ - 1]; }
  _GLIBCXX20_CONSTEXPR const C &back() const noexcept {
    return data()[size_ - 1];
  }

  // [string.append]
  _GLIBCXX20_CONSTEXPR basic_string &append(const C *chars, size_type n) {
    if (n > capacity_ - size_) {
      // The characters may be those of this string.
      size_type old_capacity = capacity_;
      C *old = __grow(size_ + n);
      __copy(data_ + size_, chars, n);
      __deallocate(old, old_capacity);
    } else {
      __copy(data_ + size_, chars, n);
    }
    if (n != 0) {
      __set_size(size_ + n);
    }
    return *this;
  }
  _GLIBCXX20_CONSTEXPR basic_string &append(const C *chars) {
    return append(chars, __length(chars));
  }
  _GLIBCXX20_CONSTEXPR basic_string &append(const basic_string &other) {
    return append(other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR basic_string &append(const basic_string &other,
                                            size_type pos, size_type n = npos) {
    other.__check(pos, "basic_string::append");
    return append(other.data() + pos, other.__limit(pos, n));
  }
  _GLIBCXX20_CONSTEXPR basic_string &append(size_type n, C c) {
    if (n > capacity_ - size_) {
      __reallocate(__next_capacity(size_ + n));
    }
    for (size_type i = 0; i < n; ++i) {
      data_[size_ + i] = c;
    }
    if (n != 0) {
      __set_size(size_ + n);
    }
    return *this;
  }
  template <class It, class = _RequireInputIter<It>>
  _GLIBCXX20_CONSTEXPR basic_string &append(It first, It last) {
    basic_string chars;
    for (; first != last; ++first) {
      chars.push_back(*first);
    }
    return append(chars);
  }
  _GLIBCXX20_CONSTEXPR basic_string &append(initializer_list<C> list) {
    return append(list.begin(), list.size());
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> append(const V &chars) {
    basic_string_view<C, T> view = chars;
    return append(view.data(), view.size());
  }
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> append(
      const V &chars, size_type pos, size_type n = npos) {
    return append(basic_string_view<C, T>(chars).substr(pos, n));
  }
#endif
  _GLIBCXX20_CONSTEXPR basic_string &operator+=(const basic_string &other) {
    return append(other);
  }
  _GLIBCXX20_CONSTEXPR basic_string &operator+=(const C *chars) {
    return append(chars);
  }
  _GLIBCXX20_CONSTEXPR basic_string &operator+=(C c) { return append(1, c); }
  _GLIBCXX20_CONSTEXPR basic_string &operator+=(initializer_list<C> list) {
    return append(list);
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> operator+=(const V &chars) {
    return append(chars);
  }
#endif
#ifdef __cpp_lib_containers_ranges
  template <ranges::input_range R>
  constexpr basic_string &append_range(R && range) {
    for (auto &&c : range) {
      push_back(c);
    }
    return *this;
  }
#endif
  _GLIBCXX20_CONSTEXPR void push_back(C c) { append(1, c); }
  _GLIBCXX20_CONSTEXPR void pop_back() noexcept { __set_size(size_ - 1); }

  // [string.assign]
  _GLIBCXX20_CONSTEXPR basic_string &assign(const basic_string &other) {
    return this == &other ? *this : assign(other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR basic_string &assign(basic_string && other) noexcept {
    if (this != &other) {
      if (std::__cpp2rust_takes_memory(allocator_, other.allocator_)) {
        __deallocate(data_, capacity_);
        __release();
        std::__cpp2rust_move_allocator(allocator_, other.allocator_);
        __take(other);
      } else {
        assign(other.data(), other.size_);
        other.clear();
      }
    }
    return *this;
  }
  _GLIBCXX20_CONSTEXPR basic_string &assign(const C *chars, size_type n) {
    return replace(0, size_, chars, n);
  }
  _GLIBCXX20_CONSTEXPR basic_string &assign(const C *chars) {
    return assign(chars, __length(chars));
  }
  _GLIBCXX20_CONSTEXPR basic_string &assign(const basic_string &other,
                                            size_type pos, size_type n = npos) {
    other.__check(pos, "basic_string::assign");
    return assign(other.data() + pos, other.__limit(pos, n));
  }
  _GLIBCXX20_CONSTEXPR basic_string &assign(size_type n, C c) {
    clear();
    return append(n, c);
  }
  template <class It, class = _RequireInputIter<It>>
  _GLIBCXX20_CONSTEXPR basic_string &assign(It first, It last) {
    return assign(basic_string(first, last));
  }
  _GLIBCXX20_CONSTEXPR basic_string &assign(initializer_list<C> list) {
    return assign(list.begin(), list.size());
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> assign(const V &chars) {
    basic_string_view<C, T> view = chars;
    return assign(view.data(), view.size());
  }
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> assign(
      const V &chars, size_type pos, size_type n = npos) {
    return assign(basic_string_view<C, T>(chars).substr(pos, n));
  }
#endif

  // [string.insert]
  _GLIBCXX20_CONSTEXPR basic_string &insert(size_type pos, const C *chars,
                                            size_type n) {
    __check(pos, "basic_string::insert");
    return replace(pos, 0, chars, n);
  }
  _GLIBCXX20_CONSTEXPR basic_string &insert(size_type pos, const C *chars) {
    return insert(pos, chars, __length(chars));
  }
  _GLIBCXX20_CONSTEXPR basic_string &insert(size_type pos,
                                            const basic_string &other) {
    return insert(pos, other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR basic_string &insert(
      size_type pos, const basic_string &other, size_type other_pos,
      size_type n = npos) {
    other.__check(other_pos, "basic_string::insert");
    return insert(pos, other.data() + other_pos, other.__limit(other_pos, n));
  }
  _GLIBCXX20_CONSTEXPR basic_string &insert(size_type pos, size_type n, C c) {
    return insert(pos, basic_string(n, c));
  }
  template <class P, __if_iterator<P> = 0>
  _GLIBCXX20_CONSTEXPR iterator insert(P position, C c) {
    size_type pos = position - begin();
    insert(pos, 1, c);
    return begin() + pos;
  }
  template <class P, __if_iterator<P> = 0>
  _GLIBCXX20_CONSTEXPR iterator insert(P position, size_type n, C c) {
    size_type pos = position - begin();
    insert(pos, n, c);
    return begin() + pos;
  }
  template <class It, class P, __if_iterator<P> = 0,
            class = _RequireInputIter<It>>
  _GLIBCXX20_CONSTEXPR iterator insert(P position, It first, It last) {
    size_type pos = position - begin();
    insert(pos, basic_string(first, last));
    return begin() + pos;
  }
  template <class P, __if_iterator<P> = 0>
  _GLIBCXX20_CONSTEXPR iterator insert(P position, initializer_list<C> list) {
    size_type pos = position - begin();
    insert(pos, list.begin(), list.size());
    return begin() + pos;
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> insert(size_type pos,
                                                           const V &chars) {
    basic_string_view<C, T> view = chars;
    return insert(pos, view.data(), view.size());
  }
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> insert(
      size_type pos, const V &chars, size_type chars_pos, size_type n = npos) {
    return insert(pos, basic_string_view<C, T>(chars).substr(chars_pos, n));
  }
#endif

  // [string.erase]
  _GLIBCXX20_CONSTEXPR basic_string &erase(size_type pos = 0,
                                           size_type n = npos) {
    __check(pos, "basic_string::erase");
    n = __limit(pos, n);
    if (n != 0) {
      __copy(data_ + pos, data_ + pos + n, size_ - pos - n);
      __set_size(size_ - n);
    }
    return *this;
  }
  template <class P, __if_iterator<P> = 0>
  _GLIBCXX20_CONSTEXPR iterator erase(P position) {
    size_type pos = position - begin();
    erase(pos, 1);
    return begin() + pos;
  }
  template <class P, class Q, __if_iterator<P> = 0, __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR iterator erase(P first, Q last) {
    size_type pos = first - begin();
    erase(pos, last - first);
    return begin() + pos;
  }

  // [string.replace]
  _GLIBCXX20_CONSTEXPR basic_string &replace(
      size_type pos, size_type n, const C *chars, size_type chars_n) {
    __check(pos, "basic_string::replace");
    n = __limit(pos, n);
    if (chars_n == 0) {
      return erase(pos, n);
    }
    // The characters may be those of this string.
    size_type size = size_ - n + chars_n;
    size_type capacity = size > capacity_ ? __next_capacity(size) : capacity_;
    C *replaced = __allocate(capacity);
    __copy(replaced, data(), pos);
    __copy(replaced + pos, chars, chars_n);
    __copy(replaced + pos + chars_n, data() + pos + n, size_ - pos - n);
    __deallocate(data_, capacity_);
    capacity_ = capacity;
    data_ = replaced;
    __set_size(size);
    return *this;
  }
  _GLIBCXX20_CONSTEXPR basic_string &replace(size_type pos, size_type n,
                                             const C *chars) {
    return replace(pos, n, chars, __length(chars));
  }
  _GLIBCXX20_CONSTEXPR basic_string &replace(size_type pos, size_type n,
                                             const basic_string &other) {
    return replace(pos, n, other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR basic_string &replace(
      size_type pos, size_type n, const basic_string &other,
      size_type other_pos, size_type other_n = npos) {
    other.__check(other_pos, "basic_string::replace");
    return replace(pos, n, other.data() + other_pos,
                   other.__limit(other_pos, other_n));
  }
  _GLIBCXX20_CONSTEXPR basic_string &replace(size_type pos, size_type n,
                                             size_type c_n, C c) {
    return replace(pos, n, basic_string(c_n, c));
  }
  template <class P, class Q, __if_iterator<P> = 0, __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR basic_string &replace(P first, Q last,
                                             const basic_string &other) {
    return replace(first - begin(), last - first, other);
  }
  template <class P, class Q, __if_iterator<P> = 0, __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR basic_string &replace(P first, Q last, const C *chars,
                                             size_type n) {
    return replace(first - begin(), last - first, chars, n);
  }
  template <class P, class Q, __if_iterator<P> = 0, __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR basic_string &replace(P first, Q last, const C *chars) {
    return replace(first - begin(), last - first, chars);
  }
  template <class P, class Q, __if_iterator<P> = 0, __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR basic_string &replace(P first, Q last, size_type n,
                                             C c) {
    return replace(first - begin(), last - first, n, c);
  }
  template <class It, class P, class Q, __if_iterator<P> = 0,
            __if_iterator<Q> = 0, class = _RequireInputIter<It>>
  _GLIBCXX20_CONSTEXPR basic_string &replace(P first, Q last, It other_first,
                                             It other_last) {
    return replace(first - begin(), last - first,
                   basic_string(other_first, other_last));
  }
  template <class P, class Q, __if_iterator<P> = 0, __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR basic_string &replace(P first, Q last,
                                             initializer_list<C> list) {
    return replace(first - begin(), last - first, list.begin(), list.size());
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> replace(
      size_type pos, size_type n, const V &chars) {
    basic_string_view<C, T> view = chars;
    return replace(pos, n, view.data(), view.size());
  }
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> replace(
      size_type pos, size_type n, const V &chars, size_type chars_pos,
      size_type chars_n = npos) {
    return replace(pos, n,
                   basic_string_view<C, T>(chars).substr(chars_pos, chars_n));
  }
  template <class V, class P, class Q, __if_iterator<P> = 0,
            __if_iterator<Q> = 0>
  _GLIBCXX20_CONSTEXPR __if_view<V, basic_string &> replace(P first, Q last,
                                                            const V &chars) {
    return replace(first - begin(), last - first, chars);
  }
#endif

  _GLIBCXX20_CONSTEXPR size_type copy(C * to, size_type n, size_type pos = 0)
      const {
    __check(pos, "basic_string::copy");
    n = __limit(pos, n);
    if constexpr (is_same<T, char_traits<C>>::value) {
      __copy(to, data() + pos, n);
    } else {
      T::copy(to, data() + pos, n);
    }
    return n;
  }
  _GLIBCXX20_CONSTEXPR void swap(basic_string & other) noexcept {
    basic_string old(std::move(other));
    other = std::move(*this);
    *this = std::move(old);
  }

  // [string.ops]
  _GLIBCXX20_CONSTEXPR const C *c_str() const noexcept { return data(); }
  _GLIBCXX20_CONSTEXPR const C *data() const noexcept {
    return data_ ? data_ : &empty_;
  }
#if __cplusplus >= 201703L
  _GLIBCXX20_CONSTEXPR C *data() noexcept { return __data(); }
#endif
  _GLIBCXX20_CONSTEXPR A get_allocator() const noexcept { return allocator_; }

  _GLIBCXX20_CONSTEXPR size_type find(const C *chars, size_type pos,
                                      size_type n) const noexcept {
    for (; pos <= size_ && n <= size_ - pos; ++pos) {
      if (__has_at(pos, chars, n)) {
        return pos;
      }
    }
    return npos;
  }
  _GLIBCXX20_CONSTEXPR size_type rfind(const C *chars, size_type pos,
                                       size_type n) const noexcept {
    if (n > size_) {
      return npos;
    }
    for (pos = pos < size_ - n ? pos : size_ - n;; --pos) {
      if (__has_at(pos, chars, n)) {
        return pos;
      }
      if (pos == 0) {
        return npos;
      }
    }
  }
  _GLIBCXX20_CONSTEXPR size_type find_first_of(const C *chars, size_type pos,
                                               size_type n) const noexcept {
    return __find_first(chars, pos, n, true);
  }
  _GLIBCXX20_CONSTEXPR size_type find_first_not_of(
      const C *chars, size_type pos, size_type n) const noexcept {
    return __find_first(chars, pos, n, false);
  }
  _GLIBCXX20_CONSTEXPR size_type find_last_of(const C *chars, size_type pos,
                                              size_type n) const noexcept {
    return __find_last(chars, pos, n, true);
  }
  _GLIBCXX20_CONSTEXPR size_type find_last_not_of(const C *chars, size_type pos,
                                                  size_type n) const noexcept {
    return __find_last(chars, pos, n, false);
  }

#define __CPP2RUST_STRING_FIND(f, start)                                       \
  _GLIBCXX20_CONSTEXPR size_type f(const basic_string &other,                  \
                                   size_type pos = start) const noexcept {     \
    return f(other.data(), pos, other.size_);                                  \
  }                                                                            \
  _GLIBCXX20_CONSTEXPR size_type f(const C *chars, size_type pos = start)      \
      const {                                                                  \
    return f(chars, pos, __length(chars));                                     \
  }                                                                            \
  _GLIBCXX20_CONSTEXPR size_type f(C c, size_type pos = start)                 \
      const noexcept {                                                         \
    return f(&c, pos, 1);                                                      \
  }
  __CPP2RUST_STRING_FIND(find, 0)
  __CPP2RUST_STRING_FIND(rfind, npos)
  __CPP2RUST_STRING_FIND(find_first_of, 0)
  __CPP2RUST_STRING_FIND(find_first_not_of, 0)
  __CPP2RUST_STRING_FIND(find_last_of, npos)
  __CPP2RUST_STRING_FIND(find_last_not_of, npos)
#undef __CPP2RUST_STRING_FIND
#if __cplusplus >= 201703L
#define __CPP2RUST_STRING_FIND(f, start)                                       \
  template <class V>                                                           \
  _GLIBCXX20_CONSTEXPR __if_view<V, size_type> f(                              \
      const V &chars, size_type pos = start) const noexcept {                  \
    basic_string_view<C, T> view = chars;                                      \
    return f(view.data(), pos, view.size());                                   \
  }
  __CPP2RUST_STRING_FIND(find, 0)
  __CPP2RUST_STRING_FIND(rfind, npos)
  __CPP2RUST_STRING_FIND(find_first_of, 0)
  __CPP2RUST_STRING_FIND(find_first_not_of, 0)
  __CPP2RUST_STRING_FIND(find_last_of, npos)
  __CPP2RUST_STRING_FIND(find_last_not_of, npos)
#undef __CPP2RUST_STRING_FIND
#endif

  _GLIBCXX20_CONSTEXPR basic_string substr(size_type pos = 0,
                                           size_type n = npos) const {
    __check(pos, "basic_string::substr");
    return basic_string(data() + pos, __limit(pos, n));
  }

  _GLIBCXX20_CONSTEXPR int compare(const basic_string &other) const noexcept {
    return __compare(data(), size_, other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR int compare(const C *chars) const {
    return __compare(data(), size_, chars, __length(chars));
  }
  _GLIBCXX20_CONSTEXPR int compare(size_type pos, size_type n, const C *chars,
                                   size_type chars_n) const {
    __check(pos, "basic_string::compare");
    return __compare(data() + pos, __limit(pos, n), chars, chars_n);
  }
  _GLIBCXX20_CONSTEXPR int compare(size_type pos, size_type n, const C *chars)
      const {
    return compare(pos, n, chars, __length(chars));
  }
  _GLIBCXX20_CONSTEXPR int compare(size_type pos, size_type n,
                                   const basic_string &other) const {
    return compare(pos, n, other.data(), other.size_);
  }
  _GLIBCXX20_CONSTEXPR int compare(
      size_type pos, size_type n, const basic_string &other,
      size_type other_pos, size_type other_n = npos) const {
    other.__check(other_pos, "basic_string::compare");
    return compare(pos, n, other.data() + other_pos,
                   other.__limit(other_pos, other_n));
  }
#if __cplusplus >= 201703L
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, int> compare(const V &chars) const {
    basic_string_view<C, T> view = chars;
    return __compare(data(), size_, view.data(), view.size());
  }
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, int> compare(size_type pos, size_type n,
                                                 const V &chars) const {
    basic_string_view<C, T> view = chars;
    return compare(pos, n, view.data(), view.size());
  }
  template <class V>
  _GLIBCXX20_CONSTEXPR __if_view<V, int> compare(
      size_type pos, size_type n, const V &chars, size_type chars_pos,
      size_type chars_n = npos) const {
    return compare(pos, n,
                   basic_string_view<C, T>(chars).substr(chars_pos, chars_n));
  }
#endif

#if __cplusplus >= 202002L
  constexpr bool starts_with(basic_string_view<C, T> chars) const noexcept {
    return basic_string_view<C, T>(*this).starts_with(chars);
  }
  constexpr bool starts_with(C c) const noexcept {
    return size_ != 0 && T::eq(data_[0], c);
  }
  constexpr bool starts_with(const C *chars) const {
    return starts_with(basic_string_view<C, T>(chars));
  }
  constexpr bool ends_with(basic_string_view<C, T> chars) const noexcept {
    return basic_string_view<C, T>(*this).ends_with(chars);
  }
  constexpr bool ends_with(C c) const noexcept {
    return size_ != 0 && T::eq(data_[size_ - 1], c);
  }
  constexpr bool ends_with(const C *chars) const {
    return ends_with(basic_string_view<C, T>(chars));
  }
#endif
#if __cplusplus >= 202302L
  constexpr bool contains(basic_string_view<C, T> chars) const noexcept {
    return find(chars) != npos;
  }
  constexpr bool contains(C c) const noexcept { return find(c) != npos; }
  constexpr bool contains(const C *chars) const { return find(chars) != npos; }
#endif

  // [string.op.plus]. The functions that aren't templates are preferred over
  // those of the library.
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(const basic_string &a,
                                                     const basic_string &b) {
    return __concat(a.data(), a.size_, b.data(), b.size_);
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(const basic_string &a,
                                                     const C *b) {
    return __concat(a.data(), a.size_, b, __length(b));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(const C *a,
                                                     const basic_string &b) {
    return __concat(a, __length(a), b.data(), b.size_);
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(const basic_string &a,
                                                     C b) {
    return __concat(a.data(), a.size_, &b, 1);
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(C a,
                                                     const basic_string &b) {
    return __concat(&a, 1, b.data(), b.size_);
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(basic_string &&a,
                                                     const basic_string &b) {
    return std::move(a.append(b));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(basic_string &&a,
                                                     const C *b) {
    return std::move(a.append(b));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(basic_string &&a, C b) {
    return std::move(a.append(1, b));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(const basic_string &a,
                                                     basic_string &&b) {
    return std::move(b.insert(0, a));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(basic_string &&a,
                                                     basic_string &&b) {
    return std::move(a.append(b));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(const C *a,
                                                     basic_string &&b) {
    return std::move(b.insert(0, a));
  }
  friend _GLIBCXX20_CONSTEXPR basic_string operator+(C a, basic_string &&b) {
    return std::move(b.insert(0, 1, a));
  }

  // [string.cmp]
  friend _GLIBCXX20_CONSTEXPR bool operator==(const basic_string &a,
                                              const basic_string &b) noexcept {
    return a.size_ == b.size_ && a.compare(b) == 0;
  }
  friend _GLIBCXX20_CONSTEXPR bool operator==(const basic_string &a,
                                              const C *b) {
    return a.compare(b) == 0;
  }
#if __cplusplus >= 202002L
  friend constexpr auto operator<=>(const basic_string &a,
                                    const basic_string &b) noexcept {
    return basic_string_view<C, T>(a) <=> basic_string_view<C, T>(b);
  }
  friend constexpr auto operator<=>(const basic_string &a, const C *b) {
    return basic_string_view<C, T>(a) <=> basic_string_view<C, T>(b);
  }
#else
  friend bool operator==(const C *a, const basic_string &b) {
    return b.compare(a) == 0;
  }
#define __CPP2RUST_STRING_COMPARE(op)                                          \
  friend bool operator op(const basic_string &a,                               \
                          const basic_string &b) noexcept {                    \
    return a.compare(b) op 0;                                                  \
  }                                                                            \
  friend bool operator op(const basic_string &a, const C *b) {                 \
    return a.compare(b) op 0;                                                  \
  }                                                                            \
  friend bool operator op(const C *a, const basic_string &b) {                 \
    return 0 op b.compare(a);                                                  \
  }
  __CPP2RUST_STRING_COMPARE(!=)
  __CPP2RUST_STRING_COMPARE(<)
  __CPP2RUST_STRING_COMPARE(>)
  __CPP2RUST_STRING_COMPARE(<=)
  __CPP2RUST_STRING_COMPARE(>=)
#undef __CPP2RUST_STRING_COMPARE
#endif

  // [string.special]
#ifdef __CPP2RUST_STREAMS
  // The streams have rules for std::string.
  friend basic_ostream<C, T> &operator<<(basic_ostream<C, T> &os,
                                         const basic_string &s) {
    return os << basic_string_view<C, T>(s);
  }
  friend basic_istream<C, T> &operator>>(basic_istream<C, T> &is,
                                         basic_string &s) {
    typedef basic_string<C, T> standard;
    if constexpr (!is_same<standard, basic_string>::value) {
      standard read;
      is >> read;
      s.assign(read.data(), read.size());
    } else {
      typedef ctype<typename T::char_type> kinds;
      typename basic_istream<C, T>::sentry sentry(is, false);
      if (sentry) {
        s.clear();
        const kinds &facet = use_facet<kinds>(is.getloc());
        size_type limit =
            is.width() > 0 ? static_cast<size_type>(is.width()) : npos;
        typename T::int_type next = is.rdbuf()->sgetc();
        while (s.size() < limit && !T::eq_int_type(next, T::eof()) &&
               !facet.is(kinds::space, T::to_char_type(next))) {
          s.push_back(T::to_char_type(next));
          next = is.rdbuf()->snextc();
        }
        is.width(0);
        bool at_end = s.size() < limit && T::eq_int_type(next, T::eof());
        if (at_end && s.empty()) {
          is.setstate(is.eofbit | is.failbit);
        } else if (at_end || s.empty()) {
          is.setstate(at_end ? is.eofbit : is.failbit);
        }
      }
    }
    return is;
  }
  friend basic_istream<C, T> &getline(basic_istream<C, T> & is,
                                      basic_string & s, C delimiter) {
    typedef basic_string<C, T> standard;
    if constexpr (!is_same<standard, basic_string>::value) {
      standard read;
      getline(is, read, delimiter);
      s.assign(read.data(), read.size());
    } else {
      typename basic_istream<C, T>::sentry sentry(is, true);
      if (sentry) {
        s.clear();
        typename T::int_type next = is.rdbuf()->sbumpc();
        while (!T::eq_int_type(next, T::eof()) &&
               !T::eq(T::to_char_type(next), delimiter)) {
          s.push_back(T::to_char_type(next));
          next = is.rdbuf()->sbumpc();
        }
        if (T::eq_int_type(next, T::eof())) {
          is.setstate(s.empty() ? is.eofbit | is.failbit : is.eofbit);
        }
      }
    }
    return is;
  }
  friend basic_istream<C, T> &getline(basic_istream<C, T> & is,
                                      basic_string & s) {
    return getline(is, s, C('\n'));
  }
#endif
  friend _GLIBCXX20_CONSTEXPR void swap(basic_string & a,
                                        basic_string & b) noexcept {
    a.swap(b);
  }

private:
  // That of the strings that std::basic_string doesn't allocate.
  enum : size_type { __local = 15 / sizeof(C) };

  static _GLIBCXX20_CONSTEXPR size_type __length(const C *chars) {
    size_type n = 0;
    while (!T::eq(chars[n], C())) {
      ++n;
    }
    return n;
  }
  // The destination may start before the source in the same array.
  static _GLIBCXX20_CONSTEXPR void __copy(C * to, const C *from, size_type n) {
    for (size_type i = 0; i < n; ++i) {
      to[i] = from[i];
    }
  }
  static _GLIBCXX20_CONSTEXPR int __compare(const C *a, size_type a_n,
                                            const C *b, size_type b_n) {
    for (size_type i = 0; i < a_n && i < b_n; ++i) {
      if (T::lt(a[i], b[i])) {
        return -1;
      }
      if (T::lt(b[i], a[i])) {
        return 1;
      }
    }
    return a_n < b_n ? -1 : a_n > b_n ? 1 : 0;
  }
  static _GLIBCXX20_CONSTEXPR basic_string __concat(const C *a, size_type a_n,
                                                    const C *b, size_type b_n) {
    basic_string string;
    string.reserve(a_n + b_n);
    string.append(a, a_n);
    string.append(b, b_n);
    return string;
  }

  _GLIBCXX20_CONSTEXPR C *__data() noexcept { return data_ ? data_ : &empty_; }
  _GLIBCXX20_CONSTEXPR void __check(size_type pos, const char *what) const {
    if (pos > size_) {
      __throw_out_of_range(what);
    }
  }
  _GLIBCXX20_CONSTEXPR size_type __limit(size_type pos, size_type n) const {
    return n < size_ - pos ? n : size_ - pos;
  }
  _GLIBCXX20_CONSTEXPR void __set_size(size_type n) {
    size_ = n;
    if (data_) {
      data_[n] = C();
    }
  }
  _GLIBCXX20_CONSTEXPR void __release() {
    data_ = nullptr;
    size_ = 0;
    capacity_ = 0;
  }
  // An array for n characters and a zero.
  _GLIBCXX20_CONSTEXPR C *__allocate(size_type n) {
    if constexpr (__cpp2rust_is_std_allocator<A>::value) {
      return new C[n + 1]();
    } else {
      C *allocated = allocator_traits<A>::allocate(allocator_, n + 1);
      for (size_type i = 0; i <= n; ++i) {
        allocator_traits<A>::construct(allocator_, allocated + i);
      }
      return allocated;
    }
  }
  _GLIBCXX20_CONSTEXPR void __deallocate(C * allocated, size_type n) {
    if constexpr (__cpp2rust_is_std_allocator<A>::value) {
      delete[] allocated;
    } else if (allocated != nullptr) {
      allocator_traits<A>::deallocate(allocator_, allocated, n + 1);
    }
  }
  // Takes the characters of a string whose allocator may be another. This one
  // has allocated none.
  _GLIBCXX20_CONSTEXPR void __take(basic_string & other) {
    if (std::__cpp2rust_same_allocator(allocator_, other.allocator_)) {
      data_ = other.data_;
      size_ = other.size_;
      capacity_ = other.capacity_;
      other.__release();
    } else {
      append(other.data(), other.size_);
      other.clear();
    }
  }
  _GLIBCXX20_CONSTEXPR size_type __next_capacity(size_type n) const {
    if (n > max_size()) {
      __throw_length_error("basic_string::_M_create");
    }
    return n < 2 * capacity() && n > __local ? 2 * capacity() : n;
  }
  // Returns the previous array.
  _GLIBCXX20_CONSTEXPR C *__grow(size_type n) {
    size_type capacity = __next_capacity(n);
    C *grown = __allocate(capacity);
    __copy(grown, data_, size_);
    capacity_ = capacity;
    C *old = data_;
    data_ = grown;
    return old;
  }
  _GLIBCXX20_CONSTEXPR void __reallocate(size_type n) {
    C *moved = __allocate(n);
    __copy(moved, data_, size_);
    __deallocate(data_, capacity_);
    data_ = moved;
    capacity_ = n;
  }
  _GLIBCXX20_CONSTEXPR bool __has_at(size_type pos, const C *chars, size_type n)
      const {
    for (size_type i = 0; i < n; ++i) {
      if (!T::eq(data_[pos + i], chars[i])) {
        return false;
      }
    }
    return true;
  }
  static _GLIBCXX20_CONSTEXPR bool __has(const C *chars, size_type n, C c) {
    for (size_type i = 0; i < n; ++i) {
      if (T::eq(chars[i], c)) {
        return true;
      }
    }
    return false;
  }
  _GLIBCXX20_CONSTEXPR size_type __find_first(const C *chars, size_type pos,
                                              size_type n, bool in) const {
    for (; pos < size_; ++pos) {
      if (__has(chars, n, data_[pos]) == in) {
        return pos;
      }
    }
    return npos;
  }
  _GLIBCXX20_CONSTEXPR size_type __find_last(const C *chars, size_type pos,
                                             size_type n, bool in) const {
    for (size_type i = pos < size_ ? pos + 1 : size_; i > 0; --i) {
      if (__has(chars, n, data_[i - 1]) == in) {
        return i - 1;
      }
    }
    return npos;
  }

  C *data_;
  size_type size_;
  size_type capacity_;
  // The characters of a string that has allocated none.
  C empty_;
  A allocator_;
};
} // namespace std
