# Function Pointers

Given

```cpp
typedef int (*op_t)(int);

int inc(int x) { return x + 1; }

op_t pick() { return inc; }

int apply(op_t f) {
  if (f == nullptr) {
    return 0;
  }
  return f(10);
}
```

the unsafe model produces

```rust
pub unsafe fn inc_0(mut x: i32) -> i32 {
    return x + 1;
}
pub unsafe fn pick_1() -> Option<unsafe fn(i32) -> i32> {
    return Some(inc_0);
}
pub unsafe fn apply_2(mut f: Option<unsafe fn(i32) -> i32>) -> i32 {
    if f.is_none() {
        return 0;
    }
    return f.unwrap()(10);
}
```

and the refcount model produces

```rust
pub fn inc_0(x: i32) -> i32 {
    let x: Value<i32> = Rc::new(RefCell::new(x));
    return *x.borrow() + 1;
}
pub fn pick_1() -> FnPtr<fn(i32) -> i32> {
    return FnPtr::<fn(i32) -> i32>::new(inc_0);
}
pub fn apply_2(f: FnPtr<fn(i32) -> i32>) -> i32 {
    let f: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(f));
    if (*f.borrow()).is_null() {
        return 0;
    }
    return (*f.borrow()).call(10);
}
```

## Unsafe model

A function pointer is `Option<unsafe fn(A) -> R>`: `Option` because it can be
null, `unsafe fn` because every translated function is `unsafe`. Naming a
function where a pointer is expected wraps it in `Some(...)`, the null pointer
is `None`, a null check is `is_none()`, and a call is `f.unwrap()(args)`.
Function pointers are `Copy` and compare with `==` on the function's address.

## Refcount model

A function pointer is [`FnPtr<fn(A) -> R>`](../../runtime/fn-ptr.md), built with
`FnPtr::<fn(A) -> R>::new(f)`. A call is `f.call(args)`; the null pointer is
`FnPtr::null()` and the check is `is_null()`. `FnPtr` is not `Copy`, so storing
or passing one that already lives in a variable clones it, and equality compares
the address of the wrapped function, so a pointer stays equal to itself after
being cast.

A lambda is also an `FnPtr`, so a capture-less lambda assigned to a function
pointer is the lambda itself (see [Lambdas](./lambdas.md)).

## Pointers to members

A pointer to a data member is a `DataMemberPointer` in both models. It holds the
offset of the member in the class, or -1 if it is null, and a conversion to a
pointer to a member of a derived class adds the offset of the base. A pointer to
a member function is a `MemberFunctionPointer` of the function pointer type,
whose first parameter is the object:

```cpp
struct P {
  int a;
  int b;
  int get() const { return a; }
};

int members(P *p) {
  int P::*m = &P::b;
  int (P::*g)() const = &P::get;
  return p->*m + (p->*g)();
}
```

```rust
pub fn members_1(mut p: Ptr<P>) -> i32 {
    let mut m: DataMemberPointer = DataMemberPointer::from_offset(offset_of_field!(P, b) as isize);
    let mut g: MemberFunctionPointer<FnPtr<fn(LvalueRef<Const<P>>) -> i32>> =
        MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Const<P>>) -> i32>::new(P::get));
    return p.member::<i32>(m).read() + g.call(LvalueRef::bind(p.clone()));
}
```

In the refcount model `Ptr::member` asks the [`Record`](./traits.md#record) for
the field at the offset that has the type of the member. The members of an
anonymous union share their bytes, so a pointer to one of them is a view of the
bytes of the union. The pointer to a virtual function calls the one of the
dynamic type of the object.
