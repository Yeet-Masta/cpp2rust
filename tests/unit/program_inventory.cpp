// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Inventory system: inheritance with protected members, operator overloads,
// templates with traits, algorithms, string parsing.
#include <algorithm>
#include <cctype>
#include <deque>
#include <functional>
#include <iomanip>
#include <iostream>
#include <iterator>
#include <map>
#include <memory>
#include <numeric>
#include <queue>
#include <set>
#include <sstream>
#include <stack>
#include <string>
#include <unordered_map>
#include <utility>
#include <vector>
class Money {
  long cents_ = 0;

public:
  constexpr Money() = default;
  constexpr explicit Money(long c) : cents_(c) {}
  static Money parse(const std::string &s) {
    auto dot = s.find('.');
    long whole = std::stol(s.substr(0, dot));
    long frac = dot == std::string::npos
                    ? 0
                    : std::stol((s.substr(dot + 1) + "00").substr(0, 2));
    return Money(whole * 100 + frac);
  }
  Money &operator+=(Money o) {
    cents_ += o.cents_;
    return *this;
  }
  friend Money operator+(Money a, Money b) { return a += b; }
  friend Money operator*(Money a, int n) { return Money(a.cents_ * n); }
  friend bool operator<(Money a, Money b) { return a.cents_ < b.cents_; }
  friend bool operator==(Money a, Money b) { return a.cents_ == b.cents_; }
  friend std::ostream &operator<<(std::ostream &os, Money m) {
    auto f = os.fill('0');
    os << '$' << m.cents_ / 100 << '.' << std::setw(2) << m.cents_ % 100;
    os.fill(f);
    return os;
  }
  explicit operator double() const { return cents_ / 100.0; }
};
Money operator""_usd(unsigned long long d) {
  return Money(static_cast<long>(d) * 100);
}
class Item {
  static int next_;

protected:
  int id_;
  std::string name_;
  Money price_;

public:
  Item(std::string n, Money p) : id_(++next_), name_(std::move(n)), price_(p) {}
  virtual ~Item() = default;
  Item(const Item &) = default;
  Item &operator=(const Item &) = default;
  virtual Money price() const { return price_; }
  virtual std::unique_ptr<Item> clone() const {
    return std::make_unique<Item>(*this);
  }
  virtual void describe(std::ostream &os) const {
    os << '#' << id_ << ' ' << name_;
  }
  const std::string &name() const { return name_; }
  int id() const { return id_; }
  friend std::ostream &operator<<(std::ostream &os, const Item &i) {
    i.describe(os);
    return os << " @ " << i.price();
  }
};
int Item::next_ = 100;
class Discounted : public Item {
  int pct_;

public:
  Discounted(std::string n, Money p, int pct)
      : Item(std::move(n), p), pct_(pct) {}
  Money price() const override {
    return Money(static_cast<long>(double(price_) * (100 - pct_) + 0.5));
  }
  std::unique_ptr<Item> clone() const override {
    return std::make_unique<Discounted>(*this);
  }
  void describe(std::ostream &os) const override {
    Item::describe(os);
    os << " (-" << pct_ << "%)";
  }
};
class Bundle : public Item {
  std::vector<std::unique_ptr<Item>> parts_;

public:
  explicit Bundle(std::string n) : Item(std::move(n), Money()) {}
  Bundle(const Bundle &o) : Item(o) {
    for (auto &p : o.parts_)
      parts_.push_back(p->clone());
  }
  Bundle &add(const Item &i) {
    parts_.push_back(i.clone());
    return *this;
  }
  Money price() const override {
    return std::accumulate(
        parts_.begin(), parts_.end(), Money(),
        [](Money m, const auto &p) { return m + p->price(); });
  }
  std::unique_ptr<Item> clone() const override {
    return std::make_unique<Bundle>(*this);
  }
  void describe(std::ostream &os) const override {
    Item::describe(os);
    os << " [";
    bool first = true;
    for (auto &p : parts_) {
      if (!std::exchange(first, false))
        os << ", ";
      os << p->name();
    }
    os << ']';
  }
};
template <class T, class Cmp = std::less<T>> class TopN {
  std::priority_queue<T, std::vector<T>, Cmp> q_;
  size_t n_;

public:
  explicit TopN(size_t n) : q_(), n_(n) {}
  void push(T t) {
    q_.push(std::move(t));
    if (q_.size() > n_)
      q_.pop();
  }
  std::vector<T> drain() {
    std::vector<T> v;
    while (!q_.empty()) {
      v.push_back(q_.top());
      q_.pop();
    }
    std::reverse(v.begin(), v.end());
    return v;
  }
};
std::vector<std::string> split(const std::string &s, char d) {
  std::vector<std::string> v;
  std::istringstream is(s);
  for (std::string t; std::getline(is, t, d);)
    v.push_back(t);
  return v;
}
std::string trim(std::string s) {
  auto sp = [](unsigned char c) { return std::isspace(c); };
  s.erase(s.begin(), std::find_if_not(s.begin(), s.end(), sp));
  s.erase(std::find_if_not(s.rbegin(), s.rend(), sp).base(), s.end());
  return s;
}
bool balanced(const std::string &s) {
  std::stack<char> st;
  static const std::unordered_map<char, char> m{
      {')', '('}, {']', '['}, {'}', '{'}};
  for (char c : s) {
    if (std::string("([{").find(c) != std::string::npos)
      st.push(c);
    else if (auto it = m.find(c); it != m.end()) {
      if (st.empty() || st.top() != it->second)
        return false;
      st.pop();
    }
  }
  return st.empty();
}
int main() {
  std::vector<std::shared_ptr<Item>> shop;
  shop.push_back(std::make_shared<Item>("pen", Money::parse("1.5")));
  shop.push_back(std::make_shared<Discounted>("book", 20_usd, 15));
  Bundle b("kit");
  b.add(*shop[0]).add(*shop[1]).add(Item("cup", Money(799)));
  shop.push_back(std::make_shared<Bundle>(b));
  for (auto &i : shop)
    std::cout << *i << '\n';
  std::sort(shop.begin(), shop.end(),
            [](auto &a, auto &b) { return b->price() < a->price(); });
  std::cout << shop.front()->name() << ' ' << std::fixed << std::setprecision(1)
            << double(shop.back()->price()) << std::defaultfloat << '\n';
  TopN<std::pair<int, std::string>, std::greater<>> top(3);
  std::map<std::string, int> freq;
  for (auto &w : split("the cat and the dog and the bird", ' '))
    ++freq[w];
  for (auto &[w, n] : freq)
    top.push({n, w});
  for (auto &[n, w] : top.drain())
    std::cout << w << n << ' ';
  std::cout << '\n';
  std::cout << '[' << trim("  padded text \t") << ']' << balanced("{[()]}")
            << balanced("([)]") << '\n';
  std::multimap<int, std::string, std::greater<int>> byLen;
  for (auto &[w, n] : freq)
    byLen.emplace(w.size(), w);
  std::string joined = std::accumulate(
      std::next(byLen.begin()), byLen.end(), byLen.begin()->second,
      [](std::string a, auto &p) { return std::move(a) + "-" + p.second; });
  std::cout << joined << '\n';
  std::set<int> a{1, 2, 3, 4}, c{3, 4, 5};
  std::vector<int> out;
  std::set_symmetric_difference(a.begin(), a.end(), c.begin(), c.end(),
                                std::back_inserter(out));
  std::deque<int> dq(out.rbegin(), out.rend());
  dq.push_front(0);
  std::copy(dq.begin(), dq.end(), std::ostream_iterator<int>(std::cout, " "));
  auto [lo, hi] = std::minmax_element(dq.begin(), dq.end());
  std::cout << *lo << *hi << '\n';
  std::cout << std::boolalpha << std::is_sorted(out.begin(), out.end())
            << std::setw(8) << std::hex << std::showbase << 255 << std::dec
            << '\n';
}
