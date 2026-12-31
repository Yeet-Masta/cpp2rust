// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include <ostream>
#include <streambuf>

namespace {
class UpperBuffer : public std::streambuf {
public:
  explicit UpperBuffer(std::streambuf *to) : to_(to) {}

protected:
  int_type overflow(int_type c) override {
    if (c >= 'a' && c <= 'z') {
      c += 'A' - 'a';
    }
    return to_->sputc(traits_type::to_char_type(c));
  }

private:
  std::streambuf *to_;
};
} // namespace

void write_upper(std::ostream &out, const char *text) {
  UpperBuffer buffer(out.rdbuf());
  std::ostream upper(&buffer);
  upper << text << '\n';
}
