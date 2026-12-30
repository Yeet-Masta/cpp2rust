// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <cstdio>
#include <iostream>
#include <iterator>
#include <list>
#include <regex>
#include <string>
#include <vector>
using namespace std::regex_constants;
void show(const char *pattern, const std::string &text,
          std::regex::flag_type flags = ECMAScript,
          match_flag_type mf = match_default) {
  try {
    std::regex re(pattern, flags);
    std::smatch m;
    bool found = std::regex_search(text, m, re, mf);
    printf("/%s/ ~ '%s': %d %zu", pattern, text.c_str(), found, m.size());
    for (size_t i = 0; i < m.size(); ++i)
      printf(" [%s|%td|%td|%d]", m[i].str().c_str(), m.position(i), m.length(i),
             m[i].matched);
    if (found)
      printf(" p='%s' s='%s'", m.prefix().str().c_str(),
             m.suffix().str().c_str());
    printf(" full=%d marks=%u\n", std::regex_match(text, re, mf),
           re.mark_count());
  } catch (const std::regex_error &e) {
    printf("/%s/: error %d %s\n", pattern, (int)e.code(), e.what());
  }
}
int main() {
  show("([0-9]+)", "ab12cd34");
  show("a|ab|abc", "abc");
  show("a|ab|abc", "abc", extended);
  show("(a*)(ab)*(b*)", "abb");
  show("(a*)(ab)*(b*)", "abb", extended);
  show("^(\\w+)\\s*=\\s*(\"[^\"]*\"|\\d+)$", "key = \"some value\"");
  show("(\\w+)@(\\w+)\\.com", "me joe@example.com x");
  show("a.*?b", "aXXbYYb");
  show("a.*b", "aXXbYYb");
  show("(ab){2,3}", "abababab");
  show("(ab){2,3}?", "abababab");
  show("a{3}", "aaaa");
  show("a{2,}", "aaaa");
  show("(a{0,2}){2}b", "aaab");
  show("(a)(b)?(c)?", "ac");
  show("(a)|(b)", "b");
  show("(z)((a+)?(b+)?(c))*", "zaacbbbcac");
  show("(.*)\\1", "abcabcx");
  show("(a*)*", "b");
  show("(a*)+", "b");
  show("(?:a|b)+c", "ababc");
  show("\\bfoo\\b", "a foo b");
  show("\\Boo", "foo");
  show("foo(?=bar)", "foobaz foobar");
  show("foo(?!bar)", "foobar foobaz");
  show("(?=(a+))a*b\\1", "baaabac");
  show("x(?=^y)", "xy");
  show("[[:alpha:]_][[:alnum:]_]*", "9 x_1");
  show("[^a-c]+", "abcxyzabc");
  show("[a-z&&]+", "foo&");
  show("[\\d-]+", "1-2");
  show("[a-]+", "a-a");
  show("[-a]+", "-a");
  show("[]a]", "]a", basic);
  show("[^]a]", "]ab", basic);
  show("[[.hyphen.]x]+", "a-x");
  show("[[=a=]]+", "xAa");
  show("[\\w.]+", "$a.b");
  show("HeLLo [a-f]", "xhello C", ECMAScript | icase);
  show("(a)\\1", "aA", icase);
  show("[^X]", "xy", icase);
  show("[[:upper:]]+", "abC", icase);
  show("[A-Z]+", "abC", collate);
  show("^b", "a\nb");
  show("^b", "a\nb", ECMAScript | multiline);
  show("a$", "a\nb", ECMAScript | multiline);
  show("a$", "a\nb");
  show("a\\(b*\\)c", "xabbc", basic);
  show("a\\{2\\}", "aaa", basic);
  show("\\(a\\)\\1", "aa", basic);
  show("a+", "a+", basic);
  show("a|b", "a|b", basic);
  show("a\nb", "b", grep);
  show("a+\nb", "b", egrep);
  show("\\101\\/", "A/", awk);
  show("(a|b)*c", "abac", awk);
  show("(ab|a)(bc|c)?", "abc", extended);
  show("(ab|a)(bc|c)?", "abc");
  show("\\x41\\u0042\\t", "AB\t");
  show("\\cA", "A");
  show("\\0", std::string("a\0b", 3));
  show(".", "\n");
  show(".", "\n", extended);
  show("", "abc");
  show("a||b", "b");
  show("()", "x");
  show("$", "abc");
  show("a*", "baa");
  show("^a", "a", ECMAScript, match_not_bol);
  show("a$", "a", ECMAScript, match_not_eol);
  show("\\ba", "a", ECMAScript, match_not_bow);
  show("a*", "b", ECMAScript, match_not_null);
  show("b", "ab", ECMAScript, match_continuous);
  show("(a)(b)", "ab", nosubs);
  for (const char *bad :
       {"(",         ")",           "a)",        "(a",       "*a",
        "+",         "a**",         "a{",        "a{1",      "a{x}",
        "a{2,1}",    "a{,2}",       "[",         "[a",       "[b-a]",
        "[a-\\d]",   "[\\d-z]",     "[[:foo:]]", "[[:alpha", "[[.foo.]]",
        "[[=foo=]]", "\\",          "\\1",       "(a\\1)",   "(?<a)",
        "(?",        "\\xZ1",       "\\u12",     "\\c",      "a{99999999999}",
        "[[",        "x{70000}{2}", "a??",       "a{2}{3}",  "|",
        "(|a)",      "]",           "}",         "{1}"})
    show(bad, "aaaaaa");
  for (const char *bad : {"[a-b-c]", "[--0]", "\\(", "\\q", "a{1a}", "\\)",
                          "*a", "(*a)", "a\\{1"}) {
    show(bad, "b-0(q*a", basic);
    show(bad, "b-0(q*a", extended);
    show(bad, "b-0(q*a", awk);
  }
  try {
    std::regex r("a", basic | awk);
  } catch (std::regex_error &e) {
    printf("%s\n", e.what());
  }
}
