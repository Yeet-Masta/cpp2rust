extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(32)]
pub struct T {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut c: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (c).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%s ", (field_ref!(this, s).decay()));
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, s)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let raw_: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..128).map(|_| 0_u8).collect::<Box<[u8]>>()));
    let mut t: Ptr<T> = raw_.decay().reinterpret_cast::<T>();
    ({ construct_at_0((t).clone(), Ptr::<i8>::from_string_literal(b"a")) });
    ({ construct_at_0(t.offset((1) as isize), Ptr::<i8>::from_string_literal(b"b")) });
    ({ destroy_at_1((t).clone()) });
    ({ destroy_at_1(t.offset((1) as isize)) });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let src: Value<Box<[T]>> = Rc::new(RefCell::new(
        (0..3).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    {
        T::constructor_1(
            src.as_pointer().decay().offset(0),
            Ptr::<i8>::from_string_literal(b"x"),
        );
        T::constructor_1(
            src.as_pointer().decay().offset(1),
            Ptr::<i8>::from_string_literal(b"y"),
        );
        T::constructor_1(
            src.as_pointer().decay().offset(2),
            Ptr::<i8>::from_string_literal(b"z"),
        );
    };
    let _dtor_src = DestroyGuard::new(&src);
    ({ uninitialized_copy_2(src.decay(), src.decay().offset((3) as isize), (t).clone()) });
    ({ destroy_3((t).clone(), t.offset((3) as isize)) });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    {
        temporary!(__tmp_0: Value<T > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_0,
                T::constructor_1(__tmp_0.as_pointer(), Ptr::<i8>::from_string_literal(b"f"))
            );
            uninitialized_fill_n_4((t).clone(), 2, LvalueRef::bind(__tmp_0.as_pointer()))
        })
    };
    ({ destroy_n_5((t).clone(), 2) });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    {
        let __v: Value<(Value<Ptr<T>>, Value<Ptr<T>>)> =
            Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        ({ uninitialized_move_n_6(__v.as_pointer(), src.decay(), 2, (t).clone()) });
    };
    ({ destroy_n_5((t).clone(), 2) });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    ({ uninitialized_default_construct_n_7((t).clone(), 2) });
    ({ destroy_n_5((t).clone(), 2) });
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => 0,
            false => -1,
        }
    };
    let ib: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..4).map(|_| 0_i32).collect::<Box<[i32]>>()));
    ({ uninitialized_value_construct_8(ib.decay(), ib.decay().offset((4) as isize)) });
    printf!(b"%d\n", (*ib.borrow())[(3) as usize]);
    ({ uninitialized_copy_n_9(Ptr::<i8>::from_string_literal(b"abc"), 3, ib.decay()) });
    printf!(b"%d\n", (*ib.borrow())[(2) as usize]);
    let mut s: Ptr<Vec<i8>> = libcc2rs::c_malloc((32usize)).reinterpret_cast::<Vec<i8>>();
    {
        temporary!(__tmp_1: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_2: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_1 = Rc::new(RefCell::new(3)));
            temporary!(__tmp_2 = Rc::new(RefCell::new(('q' as i8))));
            construct_at_10(
                (s).clone(),
                RvalueRef::bind(__tmp_1.as_pointer()),
                RvalueRef::bind(__tmp_2.as_pointer()),
            )
        })
    };
    printf!(b"%s\n", (s.decay()));
    ({ destroy_at_11((s).clone()) });
    libcc2rs::c_free(((s).to_any()));
    return 0;
}
pub fn raw_address_12(object: LvalueRef<T>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_13(object: LvalueRef<i32>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn raw_address_14(object: LvalueRef<Vec<i8>>) -> AnyPtr {
    let object = object.as_pointer();
    return (object).to_any();
}
pub fn destroy_object_15(mut location: Ptr<T>) {
    {
        ({ <T as Destructible>::destroy(LvalueRef::bind((location).clone())) });
    }
}
pub fn destroy_object_16(mut location: Ptr<i32>) {
    {}
}
pub fn destroy_object_17(mut location: Ptr<Vec<i8>>) {
    {
        Destructible::destroy(ReferenceBinding::bind_lvalue((location).clone()));
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct cpp2rust_library_ConstructedRange_T_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<T>,
    #[offset(8)]
    #[byte_size(8)]
    pub current: Ptr<Ptr<T>>,
    #[offset(16)]
    pub done: bool,
}
impl cpp2rust_library_ConstructedRange_T_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, current: LvalueRef<Ptr<T>>) {
        let current = current.as_pointer();
        field!(this, first).write((current.read()));
        field!(this, current).write((current).clone());
        field!(this, done).write(false);
    }
}
impl Destructible for cpp2rust_library_ConstructedRange_T_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.done)) {
            'loop_: while ({ this.with(|__s| __s.first.clone()) } != {
                (this.with(|__s| __s.current.clone()).read())
            }) {
                'for_body: {
                    ({ destroy_object_15((this.with(|__s| __s.first.clone()))) });
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
    }
}
#[derive(TypeTraits, CppRecord)]
#[byte_size(24)]
pub struct cpp2rust_library_ConstructedRange_int_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    pub first: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub current: Ptr<Ptr<i32>>,
    #[offset(16)]
    pub done: bool,
}
impl cpp2rust_library_ConstructedRange_int_ptr_ {
    pub fn constructor_1(this: Ptr<Self>, current: LvalueRef<Ptr<i32>>) {
        let current = current.as_pointer();
        field!(this, first).write((current.read()));
        field!(this, current).write((current).clone());
        field!(this, done).write(false);
    }
}
impl Destructible for cpp2rust_library_ConstructedRange_int_ptr_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.done)) {
            'loop_: while ({ this.with(|__s| __s.first.clone()) } != {
                (this.with(|__s| __s.current.clone()).read())
            }) {
                'for_body: {
                    ({ destroy_object_16((this.with(|__s| __s.first.clone()))) });
                }
                field!(this, first).with_mut(|__v| {
                    __v.prefix_inc();
                });
            }
        }
    }
}
pub fn uninitialized_copy_2(mut first: Ptr<T>, mut last: Ptr<T>, result: Ptr<T>) -> Ptr<T> {
    let result: Value<Ptr<T>> = Rc::new(RefCell::new(result));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(
            result.as_pointer()
        ))
    );
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            {
                let __p = ({ raw_address_12(LvalueRef::bind({ (*result.borrow()).clone() })) })
                    .reinterpret_cast::<T>();
                (__p.clone()).write({ (*first.upgrade().deref()).clone() });
                __p
            };
        }
        {
            (*result.borrow_mut()).prefix_inc();
            &(first.prefix_inc())
        };
    }
    (*constructed.borrow_mut()).done = true;
    return (*result.borrow()).clone();
}
pub fn uninitialized_copy_n_9(mut first: Ptr<i8>, mut n: i32, result: Ptr<i32>) -> Ptr<i32> {
    let result: Value<Ptr<i32>> = Rc::new(RefCell::new(result));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_int_ptr_::constructor_1(LvalueRef::bind(
            result.as_pointer()
        ))
    );
    'loop_: while (n > 0) {
        'for_body: {
            {
                let __p = ({ raw_address_13(LvalueRef::bind({ (*result.borrow()).clone() })) })
                    .reinterpret_cast::<i32>();
                (__p.clone()).write(((first.read()) as i32));
                __p
            };
        }
        {
            {
                (*result.borrow_mut()).prefix_inc();
                &(first.prefix_inc())
            };
            n.prefix_dec()
        };
    }
    (*constructed.borrow_mut()).done = true;
    return (*result.borrow()).clone();
}
pub fn uninitialized_fill_n_4(first: Ptr<T>, mut n: i32, x: LvalueRef<Const<T>>) -> Ptr<T> {
    let x = x.const_cast();
    let first: Value<Ptr<T>> = Rc::new(RefCell::new(first));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(
            first.as_pointer()
        ))
    );
    'loop_: while (n > 0) {
        'for_body: {
            {
                let __p = ({ raw_address_12(LvalueRef::bind({ (*first.borrow()).clone() })) })
                    .reinterpret_cast::<T>();
                (__p.clone()).write({ (*x.upgrade().deref()).clone() });
                __p
            };
        }
        {
            (*first.borrow_mut()).prefix_inc();
            n.prefix_dec()
        };
    }
    (*constructed.borrow_mut()).done = true;
    return (*first.borrow()).clone();
}
pub fn uninitialized_default_construct_n_7(first: Ptr<T>, mut n: i32) -> Ptr<T> {
    let first: Value<Ptr<T>> = Rc::new(RefCell::new(first));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(
            first.as_pointer()
        ))
    );
    'loop_: while (n > 0) {
        'for_body: {
            {
                let __p = ({ raw_address_12(LvalueRef::bind({ (*first.borrow()).clone() })) })
                    .reinterpret_cast::<T>();
                T::constructor_1(__p.clone(), Ptr::<i8>::from_string_literal(b"d"));
                __p
            };
        }
        {
            (*first.borrow_mut()).prefix_inc();
            n.prefix_dec()
        };
    }
    (*constructed.borrow_mut()).done = true;
    return (*first.borrow()).clone();
}
pub fn uninitialized_value_construct_8(first: Ptr<i32>, mut last: Ptr<i32>) {
    let first: Value<Ptr<i32>> = Rc::new(RefCell::new(first));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_int_ptr_::constructor_1(LvalueRef::bind(
            first.as_pointer()
        ))
    );
    'loop_: while ({ (*first.borrow()).clone() } != { (last).clone() }) {
        'for_body: {
            {
                let __p = ({ raw_address_13(LvalueRef::bind({ (*first.borrow()).clone() })) })
                    .reinterpret_cast::<i32>();
                (__p.clone()).write(0_i32);
                __p
            };
        }
        (*first.borrow_mut()).prefix_inc();
    }
    (*constructed.borrow_mut()).done = true;
}
pub fn uninitialized_move_n_6(
    __return: Ptr<(Value<Ptr<T>>, Value<Ptr<T>>)>,
    mut first: Ptr<T>,
    mut n: i32,
    result: Ptr<T>,
) {
    let result: Value<Ptr<T>> = Rc::new(RefCell::new(result));
    object!(
        constructed,
        cpp2rust_library_ConstructedRange_T_ptr_::constructor_1(LvalueRef::bind(
            result.as_pointer()
        ))
    );
    'loop_: while (n > 0) {
        'for_body: {
            {
                let __p = ({ raw_address_12(LvalueRef::bind({ (*result.borrow()).clone() })) })
                    .reinterpret_cast::<T>();
                (__p.clone()).write({ (*first.upgrade().deref()).clone() });
                __p
            };
        }
        {
            {
                (*result.borrow_mut()).prefix_inc();
                &(first.prefix_inc())
            };
            n.prefix_dec()
        };
    }
    (*constructed.borrow_mut()).done = true;
    __return.write((
        Rc::new(RefCell::new(((first).clone()))),
        Rc::new(RefCell::new(({ (*result.borrow()).clone() }))),
    ));
    return;
}
pub fn destroy_at_1(mut location: Ptr<T>) {
    ({ destroy_object_15((location).clone()) });
}
pub fn destroy_at_11(mut location: Ptr<Vec<i8>>) {
    ({ destroy_object_17((location).clone()) });
}
pub fn destroy_3(mut first: Ptr<T>, mut last: Ptr<T>) {
    'loop_: while ({ (first).clone() } != { (last).clone() }) {
        'for_body: {
            ({ destroy_object_15((first).clone()) });
        }
        first.prefix_inc();
    }
}
pub fn destroy_n_5(mut first: Ptr<T>, mut n: i32) -> Ptr<T> {
    'loop_: while (n > 0) {
        'for_body: {
            ({ destroy_object_15((first).clone()) });
        }
        {
            &(first.prefix_inc());
            n.prefix_dec()
        };
    }
    return first;
}
pub fn construct_at_0(mut location: Ptr<T>, args: Ptr<i8>) -> Ptr<T> {
    {
        return {
            let __p =
                ({ raw_address_12(LvalueRef::bind((location).clone())) }).reinterpret_cast::<T>();
            T::constructor_1(__p.clone(), (args).clone());
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
pub fn construct_at_10(
    mut location: Ptr<Vec<i8>>,
    args_1: RvalueRef<i32>,
    args_2: RvalueRef<i8>,
) -> Ptr<Vec<i8>> {
    let args_1 = args_1.as_pointer();
    let args_2 = args_2.as_pointer();
    {
        return {
            let __p = ({ raw_address_14(LvalueRef::bind((location).clone())) })
                .reinterpret_cast::<Vec<i8>>();
            (__p.clone()).write(
                vec![(args_2.read()); ((args_1.read()) as usize) as usize]
                    .iter()
                    .cloned()
                    .chain(std::iter::once(0))
                    .collect::<Vec<_>>(),
            );
            __p
        };
    }
    panic!("ub: non-void function does not return a value")
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {}
