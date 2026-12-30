#include <cstdio>
#include <functional>
#include <list>
#include <queue>
#include <stack>
#include <string>
struct N {
  int d;
  std::string n;
  bool operator<(const N &o) const { return d < o.d; }
};
int main() {
  std::queue<int> q;
  q.push(1);
  q.push(2);
  q.emplace(3);
  while (!q.empty()) {
    printf("%d ", q.front());
    q.pop();
  }
  std::stack<std::string> s;
  s.push("a");
  s.emplace("b");
  s.top() += "x";
  while (s.size()) {
    printf("%s ", s.top().c_str());
    s.pop();
  }
  printf("\n");
  std::priority_queue<int> p;
  for (int x : {3, 9, 1, 7})
    p.push(x);
  while (!p.empty()) {
    printf("%d ", p.top());
    p.pop();
  }
  std::priority_queue<int, std::vector<int>, std::greater<int>> g;
  for (int x : {3, 9, 1, 7})
    g.push(x);
  while (!g.empty()) {
    printf("%d ", g.top());
    g.pop();
  }
  printf("\n");
  std::priority_queue<N> pn;
  pn.push({2, "two"});
  pn.push({5, "five"});
  printf("%s\n", pn.top().n.c_str());
  auto cmp = [](std::pair<int, int> a, std::pair<int, int> b) {
    return a.second > b.second;
  };
  std::priority_queue<std::pair<int, int>, std::vector<std::pair<int, int>>,
                      decltype(cmp)>
      pc(cmp);
  pc.push({1, 9});
  pc.push({2, 3});
  pc.emplace(3, 5);
  while (!pc.empty()) {
    auto [a, b] = pc.top();
    pc.pop();
    printf("%d-%d ", a, b);
  }
  std::stack<int, std::list<int>> sl;
  sl.push(4);
  std::stack<int, std::vector<int>> sv;
  sv.push(6);
  printf("%d %d\n", sl.top(), sv.top());
  return 0;
}
