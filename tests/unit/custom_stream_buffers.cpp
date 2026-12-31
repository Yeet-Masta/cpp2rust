// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

// Stream buffers and streams of the program.

#include <algorithm>
#include <cassert>
#include <cstdio>
#include <iostream>
#include <sstream>
#include <streambuf>
#include <string>
#include <vector>

// Writes each character to another buffer.
class UpperCase : public std::streambuf {
public:
  explicit UpperCase(std::streambuf *to) : to_(to) {}
  int count() const { return count_; }

protected:
  int_type overflow(int_type c) override {
    if (traits_type::eq_int_type(c, traits_type::eof())) {
      return traits_type::not_eof(c);
    }
    ++count_;
    return to_->sputc(static_cast<char>(c >= 'a' && c <= 'z' ? c - 32 : c));
  }
  int sync() override { return to_->pubsync(); }

private:
  std::streambuf *to_;
  int count_ = 0;
};

// Writes to many of them.
class Tee : public std::streambuf {
public:
  explicit Tee(std::vector<std::streambuf *> to) : to_(to) {}

protected:
  int overflow(int c) override {
    for (auto *buffer : to_) {
      buffer->sputc(static_cast<char>(c));
    }
    return c;
  }
  std::streamsize xsputn(const char *chars, std::streamsize n) override {
    for (auto *buffer : to_) {
      buffer->sputn(chars, n);
    }
    return n;
  }

private:
  std::vector<std::streambuf *> to_;
};

// Reads a string in blocks.
class Source : public std::streambuf {
public:
  explicit Source(const std::string &data) : data_(data) {}
  int blocks = 0;

protected:
  int underflow() override {
    size_t n = std::min<size_t>(sizeof(block_), data_.size() - at_);
    if (n == 0) {
      return EOF;
    }
    ++blocks;
    data_.copy(block_, n, at_);
    at_ += n;
    setg(block_, block_, block_ + n);
    return static_cast<unsigned char>(*gptr());
  }

private:
  std::string data_;
  size_t at_ = 0;
  char block_[4];
};

// A stream with a buffer that numbers its lines.
class Logger : public std::ostream {
  class Buffer : public std::stringbuf {
  public:
    explicit Buffer(std::ostream &out) : out_(out) {}
    ~Buffer() override {
      if (pbase() != pptr()) {
        put();
      }
    }
    int sync() override {
      put();
      return 0;
    }

  private:
    void put() {
      out_ << "[" << ++lines_ << "] " << str();
      str("");
      out_.flush();
    }
    std::ostream &out_;
    int lines_ = 0;
  };

  Buffer buffer_;

public:
  explicit Logger(std::ostream &out) : std::ostream(nullptr), buffer_(out) {
    rdbuf(&buffer_);
  }
};

struct Point {
  int x;
  int y;
  friend std::istream &operator>>(std::istream &in, Point &p) {
    char comma;
    return in >> p.x >> comma >> p.y;
  }
  friend std::ostream &operator<<(std::ostream &out, const Point &p) {
    return out << '(' << p.x << ',' << p.y << ')';
  }
};

int main() {
  std::streambuf *old = std::cout.rdbuf();
  UpperCase upper(old);
  std::cout.rdbuf(&upper);
  std::cout << "hello " << 42 << "\n";
  std::cout.rdbuf(old);
  assert(upper.count() == 9);

  std::ostringstream copy;
  Tee tee({std::cout.rdbuf(), copy.rdbuf()});
  std::ostream both(&tee);
  both << "both " << Point{1, 2} << std::endl;
  assert(copy.str() == "both (1,2)\n");

  Source source("12,34 hello world\nend");
  std::istream in(&source);
  Point point;
  std::string word;
  std::string rest;
  in >> point >> word;
  assert(point.x == 12 && point.y == 34 && word == "hello");
  std::getline(in, rest);
  assert(rest == " world" && in.good());
  std::getline(in, rest);
  assert(rest == "end" && in.eof() && source.blocks == 6);
  assert(!std::getline(in, rest));

  std::ostringstream lines;
  {
    Logger log(lines);
    log << "first " << 1 << std::endl;
    log << "second" << std::endl;
    log << "last";
  }
  assert(lines.str() == "[1] first 1\n[2] second\n[3] last");
  return 0;
}
