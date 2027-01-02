// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// [locale] and [locale.collate]. The facets of the standard are made when they
// are used first, so that a program only has the ones that it uses.
#ifndef _LOCALE_CLASSES_H
#define _LOCALE_CLASSES_H 1

#include <bits/cpp2rust_lock.h>
#include <bits/localefwd.h>
#include <clocale>
#include <cstdlib>
#include <cstring>
#include <cwchar>
#include <langinfo.h>
#include <stdexcept>
#include <string>
#include <typeinfo>
#include <vector>

// Not a system header, even if one includes it.
# 24 "bits/locale_classes.h"
namespace std {
struct __cpp2rust_locale_impl;

// Guards the indices and the lists of the facets, which grow when they are
// used, and the global locale.
inline bool &__cpp2rust_locale_lock() noexcept {
  static bool locked = false;
  return locked;
}

class locale {
public:
  typedef int category;
  static constexpr category none = 0;
  static constexpr category ctype = 1;
  static constexpr category numeric = 1 << 1;
  static constexpr category collate = 1 << 2;
  static constexpr category time = 1 << 3;
  static constexpr category monetary = 1 << 4;
  static constexpr category messages = 1 << 5;
  static constexpr category all = (1 << 6) - 1;

  class facet {
  public:
    facet(const facet &) = delete;
    facet &operator=(const facet &) = delete;

  protected:
    explicit facet(size_t references = 0)
        : references_(references != 0 ? 1 : 0) {}
    virtual ~facet() {}

  private:
    friend class locale;
    friend struct __cpp2rust_locale_impl;
    mutable size_t references_;
  };

  // The category of a facet of the standard.
  struct __category {
    category value;
  };
  class id {
  public:
    constexpr id() : index_(0), category_(none) {}
    constexpr id(__category category) : index_(0), category_(category.value) {}
    id(const id &) = delete;
    void operator=(const id &) = delete;

    size_t __index() const {
      static size_t last = 0;
      __cpp2rust_lock lock(std::__cpp2rust_locale_lock());
      if (index_ == 0) {
        index_ = ++last;
      }
      return index_;
    }
    category __get_category() const { return category_; }

  private:
    mutable size_t index_;
    category category_;
  };

  locale() noexcept;
  locale(const locale &other) noexcept;
  explicit locale(const char *name);
  explicit locale(const string &name) : locale(name.c_str()) {}
  locale(const locale &other, const char *name, category categories);
  locale(const locale &other, const string &name, category categories)
      : locale(other, name.c_str(), categories) {}
  locale(const locale &other, const locale &one, category categories);
  template <class Facet> locale(const locale &other, Facet *added);
  ~locale();
  const locale &operator=(const locale &other) noexcept;

  template <class Facet> locale combine(const locale &other) const;

  string name() const;
  bool operator==(const locale &other) const;
#if __cplusplus <= 201703L
  bool operator!=(const locale &other) const { return !(*this == other); }
#endif
  template <class C, class T, class A>
  bool operator()(const basic_string<C, T, A> &a,
                  const basic_string<C, T, A> &b) const;

  static locale global(const locale &loc);
  static const locale &classic();

  const facet *__find(const id &which) const;
  void __install(const id &which, const facet *added) const;
  // Adds a facet that is made when it is used.
  const facet *__add(const id &which, const facet *made) const;
  const string &__name_of(category category) const;

private:
  __cpp2rust_locale_impl *impl_;
};

inline bool __cpp2rust_is_classic(const string &name) {
  return name == "C" || name == "POSIX";
}

// Has the C library use a locale in this thread.
class __cpp2rust_c_locale {
public:
  __cpp2rust_c_locale(int category, const string &name)
      : locale_((locale_t)0), old_(uselocale((locale_t)0)), is_valid_(true) {
    if (old_ == LC_GLOBAL_LOCALE && setlocale(category, nullptr) == name) {
      return;
    }
    locale_ = duplocale(old_);
    locale_t changed =
        newlocale(category == LC_ALL ? LC_ALL_MASK : 1 << category,
                  name.c_str(), locale_);
    is_valid_ = changed != (locale_t)0;
    if (is_valid_) {
      locale_ = changed;
    }
    uselocale(locale_);
  }
  ~__cpp2rust_c_locale() {
    if (locale_ != (locale_t)0) {
      uselocale(old_);
      freelocale(locale_);
    }
  }
  __cpp2rust_c_locale(const __cpp2rust_c_locale &) = delete;
  __cpp2rust_c_locale &operator=(const __cpp2rust_c_locale &) = delete;

  bool is_valid() const { return is_valid_; }

private:
  locale_t locale_;
  locale_t old_;
  bool is_valid_;
};

struct __cpp2rust_locale_facet {
  const locale::facet *facet;
  locale::category category;
  // Whether it is the one that the name of the category stands for.
  bool is_made;
};
struct __cpp2rust_locale_impl {
  size_t references;
  // False if it has facets that no name stands for.
  bool is_named;
  vector<__cpp2rust_locale_facet> facets;
  // Those of the six categories, in the order of the constants, and that of the
  // other categories of the C library.
  vector<string> names;

  explicit __cpp2rust_locale_impl(const string &name)
      : references(1), is_named(true), facets(64), names(7, name) {}
  __cpp2rust_locale_impl(const __cpp2rust_locale_impl &other)
      : references(1), is_named(other.is_named), names(other.names) {
    __cpp2rust_lock lock(std::__cpp2rust_locale_lock());
    facets = other.facets;
    for (__cpp2rust_locale_facet &it : facets) {
      acquire(it.facet);
    }
  }
  ~__cpp2rust_locale_impl() {
    for (size_t i = 0; i < facets.size(); ++i) {
      set(i, nullptr, locale::none, false);
    }
  }

  static void acquire(const locale::facet *facet) {
    if (facet != nullptr) {
      __atomic_add_fetch(&facet->references_, 1, __ATOMIC_RELAXED);
    }
  }
  static void release(const locale::facet *facet) {
    if (facet != nullptr &&
        __atomic_sub_fetch(&facet->references_, 1, __ATOMIC_ACQ_REL) == 0) {
      delete facet;
    }
  }

  // Only of an object that no other thread has yet.
  void set(size_t index, const locale::facet *facet, locale::category category,
           bool is_made) {
    if (index >= facets.size()) {
      facets.resize(index + 1);
    }
    acquire(facet);
    const locale::facet *old = facets[index].facet;
    facets[index].facet = facet;
    facets[index].category = category;
    facets[index].is_made = is_made;
    release(old);
  }

  // Adds a facet that was just made, unless another thread was faster. Returns
  // the one that there is then.
  const locale::facet *add(size_t index, const locale::facet *facet,
                           locale::category category) {
    acquire(facet);
    {
      __cpp2rust_lock lock(std::__cpp2rust_locale_lock());
      if (index >= facets.size()) {
        facets.resize(index + 1);
      }
      if (facets[index].facet == nullptr) {
        facets[index].facet = facet;
        facets[index].category = category;
        facets[index].is_made = true;
        return facet;
      }
    }
    release(facet);
    return find(index);
  }
  const locale::facet *find(size_t index) const {
    __cpp2rust_lock lock(std::__cpp2rust_locale_lock());
    return index < facets.size() ? facets[index].facet : nullptr;
  }

  // Uses the names, and the facets if there are any, of some categories.
  void replace(const __cpp2rust_locale_impl &other,
               locale::category categories) {
    const __cpp2rust_locale_impl copy(other);
    for (size_t i = 1; i < facets.size(); ++i) {
      if ((facets[i].category & categories) != 0) {
        set(i, nullptr, locale::none, false);
      }
    }
    for (size_t i = 1; i < copy.facets.size(); ++i) {
      if ((copy.facets[i].category & categories) != 0) {
        set(i, copy.facets[i].facet, copy.facets[i].category,
            copy.facets[i].is_made);
      }
    }
    is_named = is_named && other.is_named;
    for (int i = 0; i < 6; ++i) {
      if ((categories & (1 << i)) != 0) {
        names[i] = other.names[i];
      }
    }
  }

  string name() const {
    static const char *const kinds[] = {
        "LC_CTYPE",    "LC_NUMERIC",   "LC_TIME",        "LC_COLLATE",
        "LC_MONETARY", "LC_MESSAGES",  "LC_PAPER",       "LC_NAME",
        "LC_ADDRESS",  "LC_TELEPHONE", "LC_MEASUREMENT", "LC_IDENTIFICATION"};
    static const int order[] = {0, 1, 3, 2, 4, 5};
    bool same = true;
    for (const string &it : names) {
      same = same && it == names[0];
    }
    if (!is_named || same) {
      return is_named ? names[0] : "*";
    }
    string result;
    for (int i = 0; i < 12; ++i) {
      if (i != 0) {
        result += ';';
      }
      result += kinds[i];
      result += '=';
      result += names[i < 6 ? order[i] : 6];
    }
    return result;
  }

  // Of a name, which is empty for the locale of the environment.
  static __cpp2rust_locale_impl *make(const char *name) {
    static const char *const kinds[] = {"LC_CTYPE",    "LC_NUMERIC",
                                        "LC_COLLATE",  "LC_TIME",
                                        "LC_MONETARY", "LC_MESSAGES"};
    if (name == nullptr) {
      throw runtime_error("locale::locale null not valid");
    }
    string text = name;
    __cpp2rust_locale_impl *impl = new __cpp2rust_locale_impl(text);
    if (text.empty()) {
      string other = environment("LANG", "C");
      string any = environment("LC_ALL", "");
      for (int i = 0; i < 7; ++i) {
        impl->names[i] = !any.empty() ? any
                         : i < 6      ? environment(kinds[i], other)
                                      : other;
      }
    } else if (text.find('=') != string::npos) {
      for (int i = 0; i < 6; ++i) {
        size_t begin = text.find(string(kinds[i]) + "=");
        if (begin != string::npos) {
          begin = text.find('=', begin) + 1;
          size_t end = text.find(';', begin);
          impl->names[i] = text.substr(
              begin, end == string::npos ? string::npos : end - begin);
        }
      }
      impl->names[6] = impl->names[0];
    }
    for (string &it : impl->names) {
      if (__cpp2rust_is_classic(it)) {
        it = "C";
      } else if (!__cpp2rust_c_locale(LC_ALL, it).is_valid()) {
        delete impl;
        throw runtime_error("locale::facet::_S_create_c_locale name not valid");
      }
    }
    return impl;
  }

private:
  static string environment(const char *variable, const string &other) {
    const char *value = getenv(variable);
    return value != nullptr && *value != '\0' ? string(value) : other;
  }
};

inline const locale &locale::classic() {
  static const locale classic("C");
  return classic;
}
// The global one, which a program changes with std::locale::global.
inline locale &__cpp2rust_global_locale() {
  static locale global(locale::classic());
  return global;
}

inline locale::locale() noexcept {
  const locale &global = __cpp2rust_global_locale();
  __cpp2rust_lock lock(std::__cpp2rust_locale_lock());
  impl_ = global.impl_;
  __atomic_add_fetch(&impl_->references, 1, __ATOMIC_RELAXED);
}
inline locale::locale(const locale &other) noexcept : impl_(other.impl_) {
  __atomic_add_fetch(&impl_->references, 1, __ATOMIC_RELAXED);
}
inline locale::locale(const char *name)
    : impl_(__cpp2rust_locale_impl::make(name)) {}
inline locale::locale(const locale &other, const locale &one,
                      category categories)
    : impl_(new __cpp2rust_locale_impl(*other.impl_)) {
  impl_->replace(*one.impl_, categories);
}
inline locale::locale(const locale &other, const char *name,
                      category categories)
    : locale(other, locale(name), categories) {}
template <class Facet>
locale::locale(const locale &other, Facet *added)
    : impl_(new __cpp2rust_locale_impl(*other.impl_)) {
  if (added != nullptr) {
    __install(Facet::id, added);
    impl_->is_named = false;
  }
}
inline locale::~locale() {
  if (__atomic_sub_fetch(&impl_->references, 1, __ATOMIC_ACQ_REL) == 0) {
    delete impl_;
  }
}
inline const locale &locale::operator=(const locale &other) noexcept {
  __atomic_add_fetch(&other.impl_->references, 1, __ATOMIC_RELAXED);
  if (__atomic_sub_fetch(&impl_->references, 1, __ATOMIC_ACQ_REL) == 0) {
    delete impl_;
  }
  impl_ = other.impl_;
  return *this;
}

inline string locale::name() const { return impl_->name(); }
inline bool locale::operator==(const locale &other) const {
  return impl_ == other.impl_ || (impl_->is_named && other.impl_->is_named &&
                                  impl_->names == other.impl_->names);
}
inline locale locale::global(const locale &loc) {
  locale &global = __cpp2rust_global_locale();
  locale old = loc;
  {
    __cpp2rust_lock lock(std::__cpp2rust_locale_lock());
    std::swap(global.impl_, old.impl_);
  }
  if (loc.name() != "*") {
    setlocale(LC_ALL, loc.name().c_str());
  }
  return old;
}

inline const locale::facet *locale::__find(const id &which) const {
  return impl_->find(which.__index());
}
inline void locale::__install(const id &which, const facet *added) const {
  impl_->set(which.__index(), added, which.__get_category(), false);
}
inline const locale::facet *locale::__add(const id &which,
                                          const facet *made) const {
  return impl_->add(which.__index(), made, which.__get_category());
}
inline const string &locale::__name_of(category category) const {
  int index = 0;
  while ((category >> index) != 1) {
    ++index;
  }
  return impl_->names[index];
}

// Makes a facet that every locale has, if this is one.
template <class Facet> struct __cpp2rust_standard_facet {
  static const Facet *make(const locale &) { return nullptr; }
};
template <class Facet> const Facet *__cpp2rust_find_facet(const locale &loc) {
  const locale::facet *found = loc.__find(Facet::id);
  if (found == nullptr) {
    found = __cpp2rust_standard_facet<Facet>::make(loc);
    if (found == nullptr) {
      return nullptr;
    }
    found = loc.__add(Facet::id, found);
  }
  return dynamic_cast<const Facet *>(found);
}
template <class Facet> bool has_facet(const locale &loc) noexcept {
  return __cpp2rust_find_facet<Facet>(loc) != nullptr;
}
template <class Facet> const Facet &use_facet(const locale &loc) {
  const Facet *found = __cpp2rust_find_facet<Facet>(loc);
  if (found == nullptr) {
    throw bad_cast();
  }
  return *found;
}

template <class Facet> locale locale::combine(const locale &other) const {
  const Facet *found = __cpp2rust_find_facet<Facet>(other);
  if (found == nullptr) {
    throw runtime_error("locale::combine locale missing facet");
  }
  locale result(*this, static_cast<Facet *>(nullptr));
  result.__install(Facet::id, found);
  result.impl_->is_named = false;
  return result;
}

// [locale.collate].
_GLIBCXX_BEGIN_NAMESPACE_CXX11
template <class C> class collate : public locale::facet {
public:
  typedef C char_type;
  typedef basic_string<C> string_type;
  static locale::id id;

  explicit collate(size_t references = 0) : locale::facet(references) {}

  int compare(const C *begin1, const C *end1, const C *begin2,
              const C *end2) const {
    return do_compare(begin1, end1, begin2, end2);
  }
  string_type transform(const C *begin, const C *end) const {
    return do_transform(begin, end);
  }
  long hash(const C *begin, const C *end) const { return do_hash(begin, end); }

protected:
  ~collate() override {}
  virtual int do_compare(const C *begin1, const C *end1, const C *begin2,
                         const C *end2) const {
    typedef char_traits<C> Traits;
    while (begin1 != end1 && begin2 != end2) {
      if (!Traits::eq(*begin1, *begin2)) {
        return Traits::lt(*begin1, *begin2) ? -1 : 1;
      }
      ++begin1;
      ++begin2;
    }
    return begin1 != end1 ? 1 : begin2 != end2 ? -1 : 0;
  }
  virtual string_type do_transform(const C *begin, const C *end) const {
    return string_type(begin, end);
  }
  virtual long do_hash(const C *begin, const C *end) const {
    unsigned long value = 0;
    for (; begin != end; ++begin) {
      value = static_cast<unsigned long>(*begin) +
              ((value << 7) | (value >> (sizeof(long) * 8 - 8)));
    }
    return static_cast<long>(value);
  }
};
template <class C>
locale::id collate<C>::id(locale::__category{locale::collate});

template <class C> class collate_byname : public collate<C> {
public:
  typedef C char_type;
  typedef basic_string<C> string_type;

  explicit collate_byname(const char *name, size_t references = 0)
      : collate<C>(references), name_(name) {}
  explicit collate_byname(const string &name, size_t references = 0)
      : collate<C>(references), name_(name) {}

protected:
  ~collate_byname() override {}
  int do_compare(const C *begin1, const C *end1, const C *begin2,
                 const C *end2) const override {
    if (__cpp2rust_is_classic(name_)) {
      return collate<C>::do_compare(begin1, end1, begin2, end2);
    }
    __cpp2rust_c_locale guard(LC_COLLATE, name_);
    string_type a(begin1, end1);
    string_type b(begin2, end2);
    size_t i = 0;
    size_t j = 0;
    // The C library compares up to a null character.
    while (true) {
      int order = __collate(a.c_str() + i, b.c_str() + j);
      if (order != 0) {
        return order < 0 ? -1 : 1;
      }
      while (i < a.size() && a[i] != C()) {
        ++i;
      }
      while (j < b.size() && b[j] != C()) {
        ++j;
      }
      if (i == a.size() || j == b.size()) {
        return i != a.size() ? 1 : j != b.size() ? -1 : 0;
      }
      ++i;
      ++j;
    }
  }
  string_type do_transform(const C *begin, const C *end) const override {
    if (__cpp2rust_is_classic(name_)) {
      return string_type(begin, end);
    }
    __cpp2rust_c_locale guard(LC_COLLATE, name_);
    string_type text(begin, end);
    vector<C> result(__transform(nullptr, text.c_str(), 0) + 1);
    __transform(result.data(), text.c_str(), result.size());
    return string_type(result.data());
  }

private:
  static int __collate(const char *a, const char *b) { return strcoll(a, b); }
  static int __collate(const wchar_t *a, const wchar_t *b) {
    return wcscoll(a, b);
  }
  static size_t __transform(char *to, const char *from, size_t n) {
    return strxfrm(to, from, n);
  }
  static size_t __transform(wchar_t *to, const wchar_t *from, size_t n) {
    return wcsxfrm(to, from, n);
  }
  string name_;
};
_GLIBCXX_END_NAMESPACE_CXX11

// Every facet has the name of its locale, which is "C" if it has none.
#define __CPP2RUST_FACET(Category, ...)                                        \
  template <> struct __cpp2rust_standard_facet<__VA_ARGS__> {                  \
    static const __VA_ARGS__ *make(const locale &loc) {                        \
      typedef __cpp2rust_facet_by_name<__VA_ARGS__>::type Named;               \
      const string &name = loc.__name_of(locale::Category);                    \
      if (__cpp2rust_is_classic(name)) {                                       \
        return new __VA_ARGS__();                                              \
      }                                                                        \
      return new Named(name);                                                  \
    }                                                                          \
  };
template <class Facet> struct __cpp2rust_facet_by_name;
template <class C> struct __cpp2rust_facet_by_name<collate<C>> {
  typedef collate_byname<C> type;
};
__CPP2RUST_FACET(collate, collate<char>)
__CPP2RUST_FACET(collate, collate<wchar_t>)

template <class C, class T, class A>
bool locale::operator()(const basic_string<C, T, A> &a,
                        const basic_string<C, T, A> &b) const {
  return use_facet<std::collate<C>>(*this).compare(
             a.data(), a.data() + a.size(), b.data(), b.data() + b.size()) < 0;
}
} // namespace std

#endif
