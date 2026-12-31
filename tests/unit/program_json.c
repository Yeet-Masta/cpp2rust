// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <ctype.h>
#include <stdarg.h>
#include <stdbool.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
typedef enum { J_NULL, J_BOOL, J_NUM, J_STR, J_ARR, J_OBJ } jtype;
typedef struct json {
  jtype type;
  union {
    bool b;
    double n;
    char *s;
    struct {
      struct json **items;
      char **keys;
      size_t len, cap;
    } c;
  } u;
} json;
typedef struct {
  const char *p;
  char err[64];
  int depth;
} parser;
static json *fail(parser *ps, const char *fmt, ...) {
  va_list ap;
  va_start(ap, fmt);
  if (!ps->err[0])
    vsnprintf(ps->err, sizeof ps->err, fmt, ap);
  va_end(ap);
  return NULL;
}
static json *mk(jtype t) {
  json *j = calloc(1, sizeof *j);
  if (!j)
    abort();
  j->type = t;
  return j;
}
static void ws(parser *p) {
  while (*p->p && isspace((unsigned char)*p->p))
    p->p++;
}
static void jfree(json *j) {
  if (!j)
    return;
  switch (j->type) {
  case J_STR:
    free(j->u.s);
    break;
  case J_ARR:
  case J_OBJ:
    for (size_t i = 0; i < j->u.c.len; i++) {
      jfree(j->u.c.items[i]);
      if (j->u.c.keys)
        free(j->u.c.keys[i]);
    }
    free(j->u.c.items);
    free(j->u.c.keys);
    break;
  default:
    break;
  }
  free(j);
}
static void push(json *c, char *k, json *v) {
  if (c->u.c.len == c->u.c.cap) {
    c->u.c.cap = c->u.c.cap ? c->u.c.cap * 2 : 2;
    c->u.c.items = realloc(c->u.c.items, c->u.c.cap * sizeof *c->u.c.items);
    if (c->type == J_OBJ)
      c->u.c.keys = realloc(c->u.c.keys, c->u.c.cap * sizeof *c->u.c.keys);
  }
  if (k)
    c->u.c.keys[c->u.c.len] = k;
  c->u.c.items[c->u.c.len++] = v;
}
static char *str(parser *p) {
  if (*p->p != '"') {
    fail(p, "expected string near '%.5s'", p->p);
    return NULL;
  }
  const char *s = ++p->p;
  size_t n = 0;
  while (*p->p && *p->p != '"') {
    if (*p->p == '\\')
      p->p++;
    p->p++;
    n++;
  }
  char *out = malloc(n + 1), *w = out;
  for (; s < p->p; s++) {
    if (*s == '\\') {
      switch (*++s) {
      case 'n':
        *w++ = '\n';
        break;
      case 't':
        *w++ = '\t';
        break;
      default:
        *w++ = *s;
      }
    } else
      *w++ = *s;
  }
  *w = 0;
  p->p++;
  return out;
}
static json *value(parser *p) {
  ws(p);
  if (++p->depth > 16)
    return fail(p, "too deep");
  json *j = NULL;
  char c = *p->p;
  if (c == '"') {
    char *s = str(p);
    if (s) {
      j = mk(J_STR);
      j->u.s = s;
    }
  } else if (c == '[' || c == '{') {
    char close = c == '[' ? ']' : '}';
    j = mk(c == '[' ? J_ARR : J_OBJ);
    p->p++;
    ws(p);
    if (*p->p == close)
      p->p++;
    else
      for (;;) {
        char *k = NULL;
        ws(p);
        if (close == '}') {
          k = str(p);
          if (!k)
            goto bad;
          ws(p);
          if (*p->p++ != ':') {
            free(k);
            fail(p, "expected ':'");
            goto bad;
          }
        }
        json *v = value(p);
        if (!v) {
          free(k);
          goto bad;
        }
        push(j, k, v);
        ws(p);
        if (*p->p == ',') {
          p->p++;
          continue;
        }
        if (*p->p == close) {
          p->p++;
          break;
        }
        fail(p, "expected ',' or '%c'", close);
        goto bad;
      }
  } else if (!strncmp(p->p, "true", 4) || !strncmp(p->p, "null", 4)) {
    j = mk(c == 't' ? J_BOOL : J_NULL);
    j->u.b = c == 't';
    p->p += 4;
  } else if (!strncmp(p->p, "false", 5)) {
    j = mk(J_BOOL);
    p->p += 5;
  } else {
    char *end;
    double d = strtod(p->p, &end);
    if (end == p->p)
      return fail(p, "unexpected '%c' (%d)", c, c);
    j = mk(J_NUM);
    j->u.n = d;
    p->p = end;
  }
  p->depth--;
  return j;
bad:
  jfree(j);
  return NULL;
}
static int out(char *buf, size_t n, const json *j) {
  int w = 0;
#define PUT(...)                                                               \
  (w += snprintf(buf ? buf + w : NULL, buf ? n - w : 0, __VA_ARGS__))
  switch (j->type) {
  case J_NULL:
    PUT("null");
    break;
  case J_BOOL:
    PUT("%s", j->u.b ? "true" : "false");
    break;
  case J_NUM:
    PUT("%g", j->u.n);
    break;
  case J_STR:
    PUT("\"%s\"", j->u.s);
    break;
  default:
    PUT("%c", j->type == J_ARR ? '[' : '{');
    for (size_t i = 0; i < j->u.c.len; i++) {
      if (i)
        PUT(",");
      if (j->type == J_OBJ)
        PUT("\"%s\":", j->u.c.keys[i]);
      w += out(buf ? buf + w : NULL, buf ? n - w : 0, j->u.c.items[i]);
    }
    PUT("%c", j->type == J_ARR ? ']' : '}');
  }
  return w;
}
static int cmp(const void *a, const void *b) {
  const json *const *x = a, *const *y = b;
  double d = (*x)->u.n - (*y)->u.n;
  return (d > 0) - (d < 0);
}
int main(void) {
  const char *tests[] = {"{\"a\": [3, 1.5, -2e2], \"b\": {\"c\": null, \"d\": "
                         "true}, \"e\": \"x\\ty\"}",
                         "[]",
                         "[1, 2",
                         "{\"k\" 1}",
                         "?",
                         "[[[[[[[[[[[[[[[[[1]]]]]]]]]]]]]]]]]",
                         "[false,{}]"};
  for (size_t i = 0; i < sizeof tests / sizeof *tests; i++) {
    parser p = {.p = tests[i]};
    json *j = value(&p);
    if (!j) {
      printf("error: %s\n", p.err);
      continue;
    }
    if (j->type == J_OBJ)
      qsort(j->u.c.items[0]->u.c.items, j->u.c.items[0]->u.c.len,
            sizeof(json *), cmp);
    int n = out(NULL, 0, j);
    char *b = malloc(n + 1);
    out(b, n + 1, j);
    printf("%d %s\n", n, b);
    free(b);
    jfree(j);
  }
  return 0;
}
