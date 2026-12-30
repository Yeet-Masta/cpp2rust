// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <algorithm>
#include <iostream>
#include <iterator>
#include <list>
#include <map>
#include <regex>
#include <sstream>
#include <string>
#include <vector>
int main() {
  std::string text = "Quick brown fox, quick red fox; the QUICK end 42 and 7";
  std::regex word("(\\w)(\\w*)");
  std::cout << std::unitbuf;
  int n = 0;
  for (std::sregex_iterator it(text.begin(), text.end(), word), end; it != end;
       ++it) {
    const std::smatch &m = *it;
    std::cout << n++ << ':' << m.str() << '@' << m.position() << ' ' << m[1]
              << '/' << m[2] << " '" << m.prefix() << "'\n";
  }
  std::regex sep("[,; ]+");
  std::vector<std::string> parts(
      std::sregex_token_iterator(text.begin(), text.end(), sep, -1),
      std::sregex_token_iterator());
  for (auto &p : parts)
    std::cout << '<' << p << '>';
  std::cout << '\n';
  std::copy(std::sregex_token_iterator(text.begin(), text.end(), word, {1, 2}),
            std::sregex_token_iterator(),
            std::ostream_iterator<std::string>(std::cout, "|"));
  std::cout << '\n';
  int subs[] = {2, -1};
  for (std::sregex_token_iterator it(text.begin(), text.end(), word, subs), end;
       it != end; it++)
    std::cout << it->str() << '.';
  std::cout << '\n';
  std::cout << std::regex_replace(text, std::regex("quick", std::regex::icase),
                                  "slow")
            << '\n';
  std::cout << std::regex_replace(text, word, "$2$1ay[$&]$$ $3$x") << '\n';
  std::cout << std::regex_replace(text, word, std::string("\\2\\1-&\\&\\"),
                                  std::regex_constants::format_sed)
            << '\n';
  std::cout << std::regex_replace(text, std::regex("(\\d+)"), "<$1|$`|$'>",
                                  std::regex_constants::format_first_only)
            << '\n';
  std::cout << std::regex_replace(text, std::regex("\\d+"), "[$&]",
                                  std::regex_constants::format_no_copy)
            << '\n';
  std::cout << std::regex_replace("abc", std::regex("x*"), "-") << '|'
            << std::regex_replace("axxbx", std::regex("x*"), "-") << '\n';
  std::regex_replace(std::ostream_iterator<char>(std::cout), text.begin(),
                     text.end(), std::regex("o"), "0");
  std::cout << '\n';
  std::cmatch cm;
  const char *url = "http://example.com:8080/path/x?q=1#frag";
  if (std::regex_match(
          url, cm,
          std::regex(
              "(\\w+)://([^:/]+)(?::(\\d+))?(/[^?#]*)?(\\?[^#]*)?(#.*)?")))
    for (auto &s : cm)
      std::cout << s << (s == "http" ? "!" : "") << ' ' << s.length() << '\n';
  std::cout << cm.format("$1 $2 $3") << ' ' << cm.ready() << cm.empty() << '\n';
  std::list<char> l(text.begin(), text.end());
  std::match_results<std::list<char>::const_iterator> lm;
  if (std::regex_search(l.cbegin(), l.cend(), lm, std::regex("(r\\w+) (f)")))
    std::cout << lm[1].str() << lm.position(2) << lm.suffix().length() << '\n';
  std::regex a("a+"), b;
  b = a;
  std::swap(a, b);
  b.assign("[0-9]", std::regex::icase);
  std::cout << std::regex_match("aaa", a) << std::regex_match("5", b)
            << (b.flags() == std::regex::icase) << '\n';
  std::regex none;
  std::cout << std::regex_search("abc", none) << none.mark_count() << '\n';
  std::smatch m1, m2;
  std::regex_search(text, m1, word);
  m2 = m1;
  std::cout << (m1 == m2) << (m1[0] < m1[1]) << (m1[0] == std::string("Quick"))
            << ("Quick" == m1[0]) << (m1[1] == 'Q') << (m1[1] != m1[2]) << '\n';
  std::wregex wre(L"(\\w+) (\\d+)");
  std::wsmatch wm;
  std::wstring ws = L"abc 123";
  std::cout << std::regex_match(ws, wm, wre) << wm.size()
            << (wm[2].str() == L"123") << '\n';
  std::string big(5000, 'a');
  big += 'b';
  std::cout << std::regex_match(big, std::regex("(a|b)*"))
            << std::regex_match(big, std::regex("a*b")) << '\n';
  std::regex letters("[a-z]+", std::regex::icase);
  std::map<std::string, int> count;
  for (std::sregex_token_iterator i(text.begin(), text.end(), letters), e;
       i != e; ++i)
    ++count[*i];
  for (auto &[k, v] : count)
    std::cout << k << '=' << v << ' ';
  std::cout << '\n';
}
