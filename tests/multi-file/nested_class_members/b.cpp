// Copyright (c) 2022-present INESC-ID.
// Distributed under the MIT license that can be found in the LICENSE file.

#include "outer.h"

Outer::Lock::Lock(int *count) : count_(count) { ++*count_; }
Outer::Lock::Lock(Lock &&other) noexcept : count_(other.count_) {
  other.count_ = nullptr;
}
Outer::Lock::~Lock() {
  if (count_)
    --*count_;
}

Outer::Adder::Adder(int amount) : amount(amount) {}
int Outer::Adder::visit(int value) { return value + amount; }

Outer::Lock Outer::lock() { return Lock(&count); }
