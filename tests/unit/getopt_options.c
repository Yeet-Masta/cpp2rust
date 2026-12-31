// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Options of all kinds, their errors, and the variables of getopt.

#define _GNU_SOURCE
#include <getopt.h>
#include <stdio.h>
#include <string.h>
#include <unistd.h>
static void run(int argc, char **argv, const char *shorts) {
  int c;
  optind = 0;
  while ((c = getopt(argc, argv, shorts)) != -1) {
    printf("%d:%s:%d:%d ", c, optarg ? optarg : "-", optind,
           c == '?' || c == ':' ? optopt : 0);
  }
  printf("|");
  for (int i = optind; i < argc; ++i)
    printf(" %s", argv[i]);
  printf("\n");
}
static void run_long(int argc, char **argv, const char *shorts, int only) {
  static int verbose;
  static const struct option options[] = {
      {"verbose", no_argument, &verbose, 7},
      {"output", required_argument, NULL, 'o'},
      {"optional", optional_argument, 0, 'p'},
      {"version", 0, 0, 'V'},
      {0, 0, 0, 0}};
  int c, index = -1;
  verbose = 0;
  optind = 0;
  while ((c = only ? getopt_long_only(argc, argv, shorts, options, &index)
                   : getopt_long(argc, argv, shorts, options, &index)) != -1) {
    printf("%d:%s:%d:%d:%d ", c, optarg ? optarg : "-", optind, index,
           c == '?' || c == ':' ? optopt : 0);
  }
  printf("| %d", verbose);
  for (int i = optind; i < argc; ++i)
    printf(" %s", argv[i]);
  printf("\n");
}
#define ARGS(...)                                                              \
  char *argv[] = {"prog", __VA_ARGS__, NULL};                                  \
  int argc = sizeof(argv) / sizeof(*argv) - 1
int main(void) {
  {
    ARGS("-a", "x", "-bval", "-c", "arg", "y", "-abz", "z");
    run(argc, argv, "ab:c:");
  }
  {
    ARGS("x", "-a", "--", "-b", "y");
    run(argc, argv, "ab:");
  }
  {
    ARGS("x", "-a");
    run(argc, argv, "+ab:");
  }
  {
    ARGS("x", "-a", "y");
    run(argc, argv, "-ab:");
  }
  {
    ARGS("-z", "-b");
    run(argc, argv, "ab:");
  }
  {
    ARGS("-z", "-b");
    run(argc, argv, ":ab:");
  }
  {
    ARGS("-dfoo", "-d", "foo", "-");
    run(argc, argv, "d::");
  }
  {
    ARGS("--verbose", "in", "--output=f", "--out", "g", "-ofile", "--optional",
         "h", "--optional=i");
    run_long(argc, argv, "o:p::", 0);
  }
  {
    ARGS("--ver", "--nope", "--verbose=3", "--output");
    run_long(argc, argv, "o:", 0);
  }
  {
    ARGS("--v", "--version", "--", "-o", "q");
    run_long(argc, argv, "o:", 0);
  }
  {
    ARGS("-verbose", "-output", "f", "-o", "g", "-x");
    run_long(argc, argv, "o:", 1);
  }
  opterr = 0;
  {
    ARGS("--nope", "-q");
    run_long(argc, argv, "", 0);
  }
  int *p = &optind;
  *p = 5;
  printf("%d\n", optind);
  return 0;
}
