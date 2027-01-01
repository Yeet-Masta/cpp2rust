// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Tables of mounted file systems, Ethernet addresses and message catalogs.
#define _GNU_SOURCE
#include <mntent.h>
#include <netinet/ether.h>
#include <nl_types.h>
#include <stdio.h>
#include <stdlib.h>
#include <string.h>
#include <unistd.h>
int main(void) {
  char name[] = "/tmp/cpp2rust-mnt-XXXXXX";
  close(mkstemp(name));
  FILE *f = setmntent(name, "w+");
  struct mntent e = {"/dev/a b", "/mnt\t1", "ext4", "rw,uid=5,noauto", 1, 2};
  printf("%d\n", addmntent(f, &e));
  e.mnt_fsname = "none\\";
  e.mnt_opts = "ro";
  addmntent(f, &e);
  fputs("# comment\n\n  x y z defaults\n", f);
  rewind(f);
  char line[100];
  while (fgets(line, sizeof line, f))
    fputs(line, stdout);
  rewind(f);
  struct mntent *m;
  while ((m = getmntent(f))) {
    printf("[%s] [%s] [%s] [%s] %d %d\n", m->mnt_fsname, m->mnt_dir,
           m->mnt_type, m->mnt_opts, m->mnt_freq, m->mnt_passno);
    char *o = hasmntopt(m, "uid");
    printf("%s %d %d\n", o ? o : "-", hasmntopt(m, "auto") == 0,
           hasmntopt(m, "rw") != 0);
  }
  printf("%d\n", endmntent(f));
  unlink(name);
  struct ether_addr *a = ether_aton("1:2:A:b:ff:0");
  puts(ether_ntoa(a));
  printf("%d\n", ether_aton("1:2:3") == 0);
  struct ether_addr b;
  char host[50];
  printf("%d ", ether_line("00:11:22:33:44:55 my-host # x", &b, host));
  printf("%s %s\n", host, ether_ntoa(&b));
  printf("%d\n", ether_line("zz", &b, host) != 0);
  nl_catd none = catopen("/nonexistent", 0);
  printf("%d %s\n", none == (nl_catd)-1, catgets(none, 1, 1, "default"));
  FILE *g = fopen("/tmp/cpp2rust.msg", "w");
  fputs("$set 1\n1 hello\n2 world %d\n$set 3\n1 three\n7 seven\n", g);
  fclose(g);
  system("gencat /tmp/cpp2rust.cat /tmp/cpp2rust.msg");
  nl_catd c = catopen("/tmp/cpp2rust.cat", NL_CAT_LOCALE);
  printf("%s ", catgets(c, 1, 1, "d"));
  printf(catgets(c, 1, 2, "d"), 5);
  printf(" %s %s %s %s\n", catgets(c, 3, 1, "d"), catgets(c, 3, 7, "d"),
         catgets(c, 2, 1, "d"), catgets(c, 1, 3, "d"));
  printf("%d\n", catclose(c));
  setenv("NLSPATH", "/none/%N:/tmp/%N.cat", 1);
  c = catopen("cpp2rust", 0);
  puts(catgets(c, 1, 1, "d"));
  catclose(c);
  unlink("/tmp/cpp2rust.cat");
  unlink("/tmp/cpp2rust.msg");
}
