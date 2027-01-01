// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <cstring>
#include <cwchar>
#include <string.h>
#include <strings.h>
// The overloads for strings that can change, and those for constant ones.
int main() {
  char s[] = "path/to/a file.txt";
  const char *c = s;
  *strchr(s, ' ') = '_';
  *std::strchr(s, '.') = ':';
  std::printf("%s %s\n", s, strchr(c, '/'));
  *static_cast<char *>(memchr(s, 'f', sizeof s)) = 'F';
  std::printf("%s %s\n", s,
              static_cast<const char *>(
                  std::memchr(static_cast<const void *>(c), 't', 10)));
  *static_cast<char *>(rawmemchr(s, 'F')) = 'G';
  std::printf("%s %s\n", s, static_cast<const char *>(rawmemchr(c, 'o')));
  *index(s, '/') = '|';
  *rindex(s, '/') = '!';
  std::printf("%s %s %s\n", s, index(c, 'a'), rindex(c, 't'));
  *strrchr(s, 't') = 'T';
  *strstr(s, "to") = 'T';
  *strpbrk(s, "!|") = '-';
  *strcasestr(s, "GILE") = 'g';
  std::printf("%s %d\n", s, strchr(s, '?') == nullptr);
  *static_cast<char *>(memrchr(s, 'T', sizeof s)) = '+';
  *strchrnul(s, '-') = ' ';
  std::printf("%s %s\n", s, basename(c));
  wchar_t w[] = L"wide text";
  *wcschr(w, L' ') = L'_';
  *wmemchr(w, L'x', 9) = L'X';
  std::printf("%ls %d\n", w, strchr(s, 0) == s + strlen(s));
}
