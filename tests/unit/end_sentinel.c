// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// The last address as the end of a string that is ended by a null.
#include <stddef.h>
#include <stdio.h>
#include <string.h>
static const char *find_end(const char *s, const char *end) {
  if (!end)
    end = (const char *)-1;
  while (s < end && *s && (s[0] != '#' || s[1] != '#'))
    s++;
  return s;
}
int main(void) {
  char buf[16];
  strcpy(buf, "local##id");
  printf("%td %td %td\n",
         find_end("name##id", NULL) - (const char *)NULL > 0 ? 1 : (ptrdiff_t)0,
         find_end(buf, NULL) - buf, find_end(buf, buf + 3) - buf);
  printf("%d %d\n", (char *)1 < buf, buf < (char *)-1);
  return 0;
}
