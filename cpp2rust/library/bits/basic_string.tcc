// -*- C++ -*-
// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Without the instantiations of std::wstring; see bits/basic_string.h.
#pragma push_macro("_GLIBCXX_USE_WCHAR_T")
#undef _GLIBCXX_USE_WCHAR_T
#include_next <bits/basic_string.tcc>
#pragma pop_macro("_GLIBCXX_USE_WCHAR_T")
