// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#ifndef _GNU_SOURCE
#define _GNU_SOURCE
#endif
#include <ctype.h>
#include <wctype.h>

int f1(int a0) { return (toupper)(a0); }

int f2(int a0) { return (isalnum)(a0); }

int f3(int a0) { return (isalpha)(a0); }

int f4(int a0) { return (isblank)(a0); }

int f5(int a0) { return (iscntrl)(a0); }

int f6(int a0) { return (isdigit)(a0); }

int f7(int a0) { return (isgraph)(a0); }

int f8(int a0) { return (islower)(a0); }

int f9(int a0) { return (isprint)(a0); }

int f10(int a0) { return (ispunct)(a0); }

int f11(int a0) { return (isspace)(a0); }

int f12(int a0) { return (isupper)(a0); }

int f13(int a0) { return (isxdigit)(a0); }

int f14(int a0) { return (tolower)(a0); }

int f15(wint_t a0) { return (iswalnum)(a0); }

int f16(wint_t a0) { return (iswalpha)(a0); }

int f17(wint_t a0) { return (iswblank)(a0); }

int f18(wint_t a0) { return (iswcntrl)(a0); }

int f19(wint_t a0) { return (iswdigit)(a0); }

int f20(wint_t a0) { return (iswgraph)(a0); }

int f21(wint_t a0) { return (iswlower)(a0); }

int f22(wint_t a0) { return (iswprint)(a0); }

int f23(wint_t a0) { return (iswpunct)(a0); }

int f24(wint_t a0) { return (iswspace)(a0); }

int f25(wint_t a0) { return (iswupper)(a0); }

int f26(wint_t a0) { return (iswxdigit)(a0); }

wint_t f27(wint_t a0) { return (towlower)(a0); }

wint_t f28(wint_t a0) { return (towupper)(a0); }

int f29(int a0) { return (isascii)(a0); }

int f30(int a0) { return (toascii)(a0); }
