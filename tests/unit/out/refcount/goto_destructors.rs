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
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_T_ {}
impl std_default_delete_T_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<T>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<T>,
}
impl std___unique_ptr_data_T_ptr__std_default_delete_T___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<T>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<T>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_T_> =
            Rc::new(RefCell::new(<std_default_delete_T_>::default()));
        std_default_delete_T_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<T>) {
        std___unique_ptr_data_T_ptr__std_default_delete_T___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_T__std_default_delete_T__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_T_ptr__std_default_delete_T___true_,
}
impl std_unique_ptr_T__std_default_delete_T__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<T> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return !((this.with(|__s| __s.data_.pointer_.clone())).is_null());
    }
}
impl Destructible for std_unique_ptr_T__std_default_delete_T__ {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_T_ptr__std_default_delete_T___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<T>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_T__std_default_delete_T__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_T__std_default_delete_T__::constructor_3_1(__return.clone(), {
        let __p = Ptr::alloc(<T as ZeroInitialization>::zero_init());
        T::constructor_1(__p.clone(), (args.read()));
        __p
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub id: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut i: i32) {
        field!(this, id).write(i);
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"+")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let mut __tmp_0 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
    }
    pub fn to_bool(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return (this.with(|__s| __s.id) > 0);
    }
}
impl Destructible for T {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        {
            {
                {
                    let __bytes = (Ptr::<i8>::from_string_literal(b"-")).to_c_u8_bytes();
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                };
                {
                    let mut __tmp_1 = { this.with(|__s| __s.id) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
                }
            };
            {
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
            }
        };
        field!(this, id).write(-1_i32);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct M {
    #[offset(0)]
    #[byte_size(4)]
    pub t: T,
}
impl M {
    pub fn constructor_1(this: Ptr<Self>) {
        T::constructor_1(field_ptr!(this, t), 9);
        let _unwind = ::libcc2rs::UnwindGuard::new({
            let this = this.clone();
            move || {
                Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
            }
        });
    }
}
impl Destructible for M {
    fn destroy(this: LvalueRef<Self>) {
        let _noexcept = ::libcc2rs::NoExcept::new();
        let this = this.as_pointer();
        '__body: {
            let i: Value<i32> = Rc::new(RefCell::new(0_i32));
            let l: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
            let mut _dtor_l = None;
            goto_block!({
                '__entry: {
                    *i.borrow_mut() = 0;
                    *l.borrow_mut() = {
                        let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                        T::constructor_1(__v.as_pointer(), 8);
                        Rc::try_unwrap(__v).ok().unwrap().into_inner()
                    };
                    _dtor_l = Some(DestroyGuard::new(&l));
                }
                'again: {
                    if ((*i.borrow_mut()).postfix_inc() < 2) {
                        object!(k, T::constructor_1(7));
                        goto!('again);
                    }
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"m ")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    };
                }
            });
        }
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, t)));
    }
}
pub fn loops_1(mut n: i32) {
    goto_block!({
        '__entry: {
            {
                object!(a, T::constructor_1(1));
                'loop_: while ({ (*a.borrow()).id } < n) {
                    'for_body: {
                        object!(b, T::constructor_1(2));
                        {
                            let mut i: i32 = 0;
                            'loop_: while (i < 4) {
                                'for_body: {
                                    object!(c, T::constructor_1(3));
                                    object!(d, T::constructor_1(4));
                                    if (i == 0) {
                                        break 'for_body;
                                    }
                                    if ({ (*a.borrow()).id } == 1) {
                                        break 'loop_;
                                    }
                                    {
                                        let __bytes = (Ptr::<i8>::from_string_literal(b"in "))
                                            .to_c_u8_bytes();
                                        libcc2rs::cout()
                                            .with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                                    };
                                    if ({ (*a.borrow()).id } == 3) {
                                        goto!('out);
                                    }
                                    if (i > 5) {
                                        break 'loop_;
                                    }
                                }
                                i.postfix_inc();
                            }
                        }
                        {
                            let __bytes = (Ptr::<i8>::from_string_literal(b"| ")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                    }
                    (*a.borrow_mut()).id.postfix_inc();
                }
            }
        }
        'out: {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"out\n")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
        }
    });
}
pub fn sw_2(mut n: i32) -> i32 {
    let p: Value<std_unique_ptr_T__std_default_delete_T__> =
        <Value<std_unique_ptr_T__std_default_delete_T__> as ZeroInitialization>::zero_init();
    let mut _dtor_p = None;
    let e: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_e = None;
    goto_block!({
        '__entry: {
            *p.borrow_mut() = {
                temporary!(__tmp_2: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    let __v: Value<std_unique_ptr_T__std_default_delete_T__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    ({
                        temporary!(__tmp_2 = Rc::new(RefCell::new(5)));
                        make_unique_0(__v.as_pointer(), RvalueRef::bind(__tmp_2.as_pointer()))
                    });
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                }
            };
            _dtor_p = Some(DestroyGuard::new(&p));
            switch!(match n {
                __v if __v == 0 => {
                    {
                        object!(a, T::constructor_1(6));
                        if (({
                            std_unique_ptr_T__std_default_delete_T__::operator_arrow(
                                LvalueRef::bind(p.as_pointer()),
                            )
                        })
                        .with(|__s| __s.id)
                            != 0)
                        {
                            goto!('two);
                        }
                        {
                            let __bytes = (Ptr::<i8>::from_string_literal(b"no")).to_c_u8_bytes();
                            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                        };
                    }
                    break;
                }
                __v if __v == 2 => 'two: {
                    {
                        let __bytes = (Ptr::<i8>::from_string_literal(b"two ")).to_c_u8_bytes();
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
                    };
                    break;
                }
                _ => {
                    {
                        object!(z, T::constructor_1(10));
                        break;
                    }
                }
            });
            *e.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 11);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_e = Some(DestroyGuard::new(&e));
            if !(n == 1) {
                goto!('__l0);
            }
            {
                object!(f, T::constructor_1(12));
                if ({
                    std_unique_ptr_T__std_default_delete_T__::to_bool(LvalueRef::bind(
                        p.as_pointer(),
                    ))
                }) {
                    goto!('end);
                }
            }
            goto!('__l1);
        }
        '__l0: {}
        'end: {
            {
                let __bytes = (Ptr::<i8>::from_string_literal(b"end ")).to_c_u8_bytes();
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put_str(&__bytes));
            };
        }
        '__l1: {
            _dtor_e = None;
            return ({
                std_unique_ptr_T__std_default_delete_T__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            })
            .with(|__s| __s.id);
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn thrower_3(mut n: i32) {
    let a: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_a = None;
    let i: Value<i32> = Rc::new(RefCell::new(0_i32));
    let b: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_b = None;
    goto_block!({
        '__entry: {
            *a.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_a = Some(DestroyGuard::new(&a));
            *i.borrow_mut() = 0;
        }
        'again: {
            *b.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_b = Some(DestroyGuard::new(&b));
            if ((*i.borrow_mut()).postfix_inc() < n) {
                {
                    _dtor_b = None;
                    goto!('again);
                };
            }
            ::libcc2rs::throw(
                Ptr::alloc((*i.borrow())),
                "int",
                [("i", |__p| Box::new(__p))],
            );
        }
    });
}
pub fn trying_4(mut n: i32) -> i32 {
    let a: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_a = None;
    let b: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
    let mut _dtor_b = None;
    goto_block!({
        '__entry: {
            *a.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 1);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_a = Some(DestroyGuard::new(&a));
        }
        'again: {
            *b.borrow_mut() = {
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_1(__v.as_pointer(), 2);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            };
            _dtor_b = Some(DestroyGuard::new(&b));
            match ::libcc2rs::catch::<i32>(&["..."], || {
                object!(c, T::constructor_1(3));
                if (n.postfix_dec() > 0) {
                    return ::libcc2rs::Flow::Goto(0);
                }
                if (n == -1_i32) {
                    return ::libcc2rs::Flow::Return(5);
                };
                ::libcc2rs::Flow::Next
            }) {
                Ok(::libcc2rs::Flow::Next) => {}
                Ok(::libcc2rs::Flow::Return(__value)) => {
                    return __value;
                }
                Ok(::libcc2rs::Flow::Goto(0)) => {
                    {
                        _dtor_b = None;
                        goto!('again);
                    };
                }
                Err(__caught) => {}
                _ => unreachable!(),
            };
            return 0;
        }
    });
    panic!("ub: non-void function does not return a value")
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    ({ loops_1(1) });
    ({ loops_1(4) });
    {
        let mut i: i32 = 0;
        'loop_: while (i < 4) {
            'for_body: {
                {
                    {
                        let mut __tmp_3 = { ({ sw_2(i) }) };
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            }
            i.postfix_inc();
        }
    }
    {
        object!(m, M::constructor_1());
    }
    {
        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
    };
    match ::libcc2rs::catch::<()>(&["i"], || {
        ({ thrower_3(2) });
        ::libcc2rs::Flow::Next
    }) {
        Ok(::libcc2rs::Flow::Next) => {}
        Err(__caught) => {
            if let Some(__thrown) = __caught.get::<Ptr<i32>>("i") {
                let mut i: i32 = (__thrown.read());
                {
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((i)));
                    };
                    {
                        libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
                    }
                };
            } else {
                unreachable!()
            }
        }
        _ => unreachable!(),
    };
    {
        {
            let mut __tmp_4 = { ({ trying_4(2) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let l: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut k: i32| -> i32 {
            {
                let q: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
                let mut _dtor_q = None;
                let w: Value<T> = <Value<T> as ZeroInitialization>::zero_init();
                let mut _dtor_w = None;
                goto_block!({
                    '__entry: {
                        *q.borrow_mut() = {
                            let __v: Value<T> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            T::constructor_1(__v.as_pointer(), 1);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                        _dtor_q = Some(DestroyGuard::new(&q));
                    }
                    're: {
                        *w.borrow_mut() = {
                            let __v: Value<T> =
                                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                            T::constructor_1(__v.as_pointer(), 2);
                            Rc::try_unwrap(__v).ok().unwrap().into_inner()
                        };
                        _dtor_w = Some(DestroyGuard::new(&w));
                        if (k.postfix_dec() != 0) {
                            {
                                _dtor_w = None;
                                goto!('re);
                            };
                        }
                        return k;
                    }
                });
                panic!("ub: non-void function does not return a value")
            }
        },
    )));
    {
        {
            let mut __tmp_5 = { ({ (*l.borrow()).call(2) }) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_5)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    0
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_T__std_default_delete_T__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_T__std_default_delete_T__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
