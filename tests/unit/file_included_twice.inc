// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#define CAT(a, b) CAT1(a, b)
#define CAT1(a, b) a##b
#define TYPE CAT(NAME, _t)
static const union TYPE { struct {
#define X(s) char CAT(str, __LINE__)[sizeof(s)];
#include LIST
#undef X
  } st; char str[1]; int total() const { struct Local { int n = sizeof(st); } l; return l.n; } } NAME = { {
#define X(s) s,
#include LIST
#undef X
} };
static int CAT(NAME, _first)() { return NAME.st.str4[0]; }
#undef TYPE
#undef CAT
#undef CAT1
