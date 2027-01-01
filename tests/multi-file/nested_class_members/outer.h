// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#pragma once

class Outer {
public:
  class Lock {
  public:
    explicit Lock(int *count);
    Lock(Lock &&other) noexcept;
    ~Lock();

  private:
    int *count_;
  };

  struct Visitor {
    virtual ~Visitor() = default;
    virtual int visit(int value) = 0;
  };
  struct Adder : Visitor {
    explicit Adder(int amount);
    int visit(int value) override;
    int amount;
  };

  Lock lock();
  int count = 0;
};
