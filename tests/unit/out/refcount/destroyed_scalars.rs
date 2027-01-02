extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static in_place_index_0: Value<std_in_place_index_t_0_> =
        Rc::new(RefCell::new(<std_in_place_index_t_0_>::default()));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Plain {
    #[offset(0)]
    pub value: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(1)]
pub struct Counted {}
impl Counted {
    pub fn constructor_1(this: Ptr<Self>) {
        (*live_1.with(Value::clone).borrow_mut()).prefix_inc();
    }
}
impl Destructible for Counted {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        (*live_1.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
thread_local!(
    pub static live_1: Value<i32> = Rc::new(RefCell::new(0));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(20)]
pub struct Stack_int_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub data: Box<[i32]>,
    #[offset(16)]
    pub size: i32,
}
impl Stack_int_ {
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> Ptr<i32> {
        let this = this.as_pointer();
        let calls = calls.as_pointer();
        calls.with_mut(|__v| {
            __v.prefix_inc();
        });
        return array_field_ptr!(this, data).offset((0) as isize);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_int_ {
    fn default() -> Self {
        {
            Stack_int_ {
                data: (0..4).map(|_| 0_i32).collect::<Box<[i32]>>(),
                size: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct Stack_double_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(4)]
    pub data: Box<[f64]>,
    #[offset(32)]
    pub size: i32,
}
impl Stack_double_ {
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> Ptr<f64> {
        let this = this.as_pointer();
        let calls = calls.as_pointer();
        calls.with_mut(|__v| {
            __v.prefix_inc();
        });
        return array_field_ptr!(this, data).offset((0) as isize);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_double_ {
    fn default() -> Self {
        {
            Stack_double_ {
                data: (0..4).map(|_| 0_f64).collect::<Box<[f64]>>(),
                size: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct Stack_int_ptr_ {
    #[offset(0)]
    #[byte_size(32)]
    #[array_len(4)]
    pub data: Box<[Ptr<i32>]>,
    #[offset(32)]
    pub size: i32,
}
impl Stack_int_ptr_ {
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> Ptr<Ptr<i32>> {
        let this = this.as_pointer();
        let calls = calls.as_pointer();
        calls.with_mut(|__v| {
            __v.prefix_inc();
        });
        return array_field_ptr!(this, data).offset((0) as isize);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_int_ptr_ {
    fn default() -> Self {
        {
            Stack_int_ptr_ {
                data: (0..4)
                    .map(|_| Ptr::<i32>::null())
                    .collect::<Box<[Ptr<i32>]>>(),
                size: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(20)]
pub struct Stack_Plain_ {
    #[offset(0)]
    #[byte_size(16)]
    #[array_len(4)]
    pub data: Box<[Plain]>,
    #[offset(16)]
    pub size: i32,
}
impl Stack_Plain_ {
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        _ = array_field_ptr!(this, data)
            .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize);
    }
    pub fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> Ptr<Plain> {
        let this = this.as_pointer();
        let calls = calls.as_pointer();
        calls.with_mut(|__v| {
            __v.prefix_inc();
        });
        return array_field_ptr!(this, data).offset((0) as isize);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Stack_Plain_ {
    fn default() -> Self {
        {
            Stack_Plain_ {
                data: (0..4).map(|_| <Plain>::default()).collect::<Box<[Plain]>>(),
                size: 4,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(move_assign, copy_assign)]
#[byte_size(8)]
pub struct Stack_Counted_ {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    pub data: Box<[Counted]>,
    #[offset(4)]
    pub size: i32,
}
impl Stack_Counted_ {
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <Counted as Destructible>::destroy(LvalueRef::bind(
                array_field_ptr!(this, data)
                    .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize),
            ))
        };
    }
    pub fn pop_through_pointer(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            <Counted as Destructible>::destroy(LvalueRef::bind(
                array_field_ptr!(this, data)
                    .offset((field!(this, size).with_mut(|__v| __v.prefix_dec().clone())) as isize),
            ))
        };
    }
    pub fn next(this: LvalueRef<Self>, calls: LvalueRef<i32>) -> Ptr<Counted> {
        let this = this.as_pointer();
        let calls = calls.as_pointer();
        calls.with_mut(|__v| {
            __v.prefix_inc();
        });
        return array_field_ptr!(this, data).offset((0) as isize);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        for __tmp_0 in 0..4 {
            Counted::constructor_1(field_ptr!(this, data).decay().offset(__tmp_0));
        }
        field!(this, size).write(4);
    }
}
pub fn test_2(mut name: Ptr<i8>) {
    let mut stack: Ptr<Stack_int_> = Ptr::alloc(<Stack_int_>::default());
    {
        Stack_int_::pop(LvalueRef::bind((stack).clone()))
    };
    {
        Stack_int_::pop_through_pointer(LvalueRef::bind((stack).clone()))
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    _ = {
        Stack_int_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    _ = {
        Stack_int_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    {
        if (*calls.borrow()) > 1 {
            {
                Stack_int_::pop(LvalueRef::bind((stack).clone()))
            };
        } else {
            {
                Stack_int_::pop_through_pointer(LvalueRef::bind((stack).clone()))
            };
        }
    };
    printf!(
        b"%s %d %d\n",
        (name).clone(),
        field!(stack, size).read(),
        *calls.borrow()
    );
    let mut last: Ptr<i32> = array_field_ptr!(stack, data).offset((2) as isize);
    _ = last.postfix_inc();
    _ = {
        (*calls.borrow_mut()).prefix_inc();
        last.postfix_dec()
    };
    printf!(
        b"%d %d\n",
        ({ (last).clone() } == { array_field_ptr!(stack, data).offset((2) as isize) }) as i32,
        *calls.borrow()
    );
}
pub fn test_3(mut name: Ptr<i8>) {
    let mut stack: Ptr<Stack_double_> = Ptr::alloc(<Stack_double_>::default());
    {
        Stack_double_::pop(LvalueRef::bind((stack).clone()))
    };
    {
        Stack_double_::pop_through_pointer(LvalueRef::bind((stack).clone()))
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    _ = {
        Stack_double_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    _ = {
        Stack_double_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    {
        if (*calls.borrow()) > 1 {
            {
                Stack_double_::pop(LvalueRef::bind((stack).clone()))
            };
        } else {
            {
                Stack_double_::pop_through_pointer(LvalueRef::bind((stack).clone()))
            };
        }
    };
    printf!(
        b"%s %d %d\n",
        (name).clone(),
        field!(stack, size).read(),
        *calls.borrow()
    );
    let mut last: Ptr<f64> = array_field_ptr!(stack, data).offset((2) as isize);
    _ = last.postfix_inc();
    _ = {
        (*calls.borrow_mut()).prefix_inc();
        last.postfix_dec()
    };
    printf!(
        b"%d %d\n",
        ({ (last).clone() } == { array_field_ptr!(stack, data).offset((2) as isize) }) as i32,
        *calls.borrow()
    );
}
pub fn test_4(mut name: Ptr<i8>) {
    let mut stack: Ptr<Stack_int_ptr_> = Ptr::alloc(<Stack_int_ptr_>::default());
    {
        Stack_int_ptr_::pop(LvalueRef::bind((stack).clone()))
    };
    {
        Stack_int_ptr_::pop_through_pointer(LvalueRef::bind((stack).clone()))
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    _ = {
        Stack_int_ptr_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    _ = {
        Stack_int_ptr_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    {
        if (*calls.borrow()) > 1 {
            {
                Stack_int_ptr_::pop(LvalueRef::bind((stack).clone()))
            };
        } else {
            {
                Stack_int_ptr_::pop_through_pointer(LvalueRef::bind((stack).clone()))
            };
        }
    };
    printf!(
        b"%s %d %d\n",
        (name).clone(),
        field!(stack, size).read(),
        *calls.borrow()
    );
    let mut last: Ptr<Ptr<i32>> = array_field_ptr!(stack, data).offset((2) as isize);
    _ = last.postfix_inc();
    _ = {
        (*calls.borrow_mut()).prefix_inc();
        last.postfix_dec()
    };
    printf!(
        b"%d %d\n",
        ({ (last).clone() } == { array_field_ptr!(stack, data).offset((2) as isize) }) as i32,
        *calls.borrow()
    );
}
pub fn test_5(mut name: Ptr<i8>) {
    let mut stack: Ptr<Stack_Plain_> = Ptr::alloc(<Stack_Plain_>::default());
    {
        Stack_Plain_::pop(LvalueRef::bind((stack).clone()))
    };
    {
        Stack_Plain_::pop_through_pointer(LvalueRef::bind((stack).clone()))
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    _ = {
        Stack_Plain_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    _ = {
        Stack_Plain_::next(
            LvalueRef::bind((stack).clone()),
            LvalueRef::bind(calls.as_pointer()),
        )
    };
    {
        if (*calls.borrow()) > 1 {
            {
                Stack_Plain_::pop(LvalueRef::bind((stack).clone()))
            };
        } else {
            {
                Stack_Plain_::pop_through_pointer(LvalueRef::bind((stack).clone()))
            };
        }
    };
    printf!(
        b"%s %d %d\n",
        (name).clone(),
        field!(stack, size).read(),
        *calls.borrow()
    );
    let mut last: Ptr<Plain> = array_field_ptr!(stack, data).offset((2) as isize);
    _ = last.postfix_inc();
    _ = {
        (*calls.borrow_mut()).prefix_inc();
        last.postfix_dec()
    };
    printf!(
        b"%d %d\n",
        ({ (last).clone() } == { array_field_ptr!(stack, data).offset((2) as isize) }) as i32,
        *calls.borrow()
    );
}
pub fn test_6(mut name: Ptr<i8>) {
    let mut stack: Ptr<Stack_Counted_> = {
        let __p = Ptr::alloc(<Stack_Counted_ as ZeroInitialization>::zero_init());
        Stack_Counted_::constructor_1(__p.clone());
        __p
    };
    {
        Stack_Counted_::pop(LvalueRef::bind((stack).clone()))
    };
    {
        Stack_Counted_::pop_through_pointer(LvalueRef::bind((stack).clone()))
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        <Counted as Destructible>::destroy(LvalueRef::bind({
            Stack_Counted_::next(
                LvalueRef::bind((stack).clone()),
                LvalueRef::bind(calls.as_pointer()),
            )
        }))
    };
    {
        <Counted as Destructible>::destroy(LvalueRef::bind({
            Stack_Counted_::next(
                LvalueRef::bind((stack).clone()),
                LvalueRef::bind(calls.as_pointer()),
            )
        }))
    };
    {
        if (*calls.borrow()) > 1 {
            {
                Stack_Counted_::pop(LvalueRef::bind((stack).clone()))
            };
        } else {
            {
                Stack_Counted_::pop_through_pointer(LvalueRef::bind((stack).clone()))
            };
        }
    };
    printf!(
        b"%s %d %d\n",
        (name).clone(),
        field!(stack, size).read(),
        *calls.borrow()
    );
    let mut last: Ptr<Counted> = array_field_ptr!(stack, data).offset((2) as isize);
    {
        <Counted as Destructible>::destroy(LvalueRef::bind(last.postfix_inc()))
    };
    {
        <Counted as Destructible>::destroy(LvalueRef::bind({
            {
                (*calls.borrow_mut()).prefix_inc();
                last.postfix_dec()
            }
        }))
    };
    printf!(
        b"%d %d\n",
        ({ (last).clone() } == { array_field_ptr!(stack, data).offset((2) as isize) }) as i32,
        *calls.borrow()
    );
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        test_2(Ptr::<i8>::from_string_literal(b"int"))
    };
    {
        test_3(Ptr::<i8>::from_string_literal(b"double"))
    };
    {
        test_4(Ptr::<i8>::from_string_literal(b"pointer"))
    };
    {
        test_5(Ptr::<i8>::from_string_literal(b"struct"))
    };
    {
        test_6(Ptr::<i8>::from_string_literal(b"counted"))
    };
    printf!(b"%d\n", live_1.with(|rc| *rc.borrow()));
    let numbers: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
    let mut p: Ptr<i32> = numbers.decay();
    {
        destroy_at_7(p.postfix_inc())
    };
    printf!(b"%d\n", p.read());
    0
}
pub fn destroy_object_8(mut location: Ptr<i32>) {
    {}
}
pub fn destroy_at_7(mut location: Ptr<i32>) {
    {
        destroy_object_8((location).clone())
    };
}
#[derive(
    Clone,
    Copy,
    Default,
    ByteRepr,
    VaArg,
    FnPtrArg,
    ZeroInitialization,
    Destructible,
    TriviallyDestructible,
)]
#[byte_size(1)]
pub struct std_in_place_index_t_0_;
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
    let _ = live_1.with(|_| ());
}
