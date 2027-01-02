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
pub struct P {
    #[offset(0)]
    pub v: i32,
}
impl P {
    pub fn operator_assign_1(this: LvalueRef<Self>, mut n: i32) -> LvalueRef<P> {
        let this = this.as_pointer();
        field!(this, v).write(n);
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign(this: LvalueRef<Self>, mut n: i32) -> LvalueRef<P> {
        let this = this.as_pointer();
        {
            field!(this, v).with_mut(|__v| *__v = *__v + n)
        };
        return LvalueRef::bind((this).clone());
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let p: Value<P> = Rc::new(RefCell::new(P { v: 1 }));
    let q: Value<P> = Rc::new(RefCell::new(P { v: 2 }));
    let s: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_s = DestroyGuard::new(&s);
    let t: Value<Vec<i8>> = Rc::new(RefCell::new({
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"y")).to_c_bytes();
        __bytes.push(0);
        __bytes
    }));
    let _dtor_t = DestroyGuard::new(&t);
    if (*a.borrow()) != 0 {
        P::operator_assign_1(LvalueRef::bind(p.as_pointer()), 5);
    } else {
        P::operator_assign_1(LvalueRef::bind(q.as_pointer()), 6);
    };
    if (*a.borrow()) != 0 {
        P::operator_add_assign(LvalueRef::bind(p.as_pointer()), 1);
    } else {
        P::operator_add_assign(LvalueRef::bind(q.as_pointer()), 2);
    };
    if (*a.borrow()) != 0 {
        &({
            P::operator_assign_1(LvalueRef::bind(p.as_pointer()), 9);
            *b.borrow_mut()
        });
    } else {
    };
    printf!(
        b"%d %d %d\n",
        { (*p.borrow()).v },
        { (*q.borrow()).v },
        *b.borrow()
    );
    if (*a.borrow()) != 0 {
        {
            let __s = (Ptr::<i8>::from_string_literal(b"abc")).to_c_bytes();
            (*s.borrow_mut()).replace_chars(0, usize::MAX, &__s);
        };
    } else {
        {
            let __s = (Ptr::<i8>::from_string_literal(b"def")).to_c_bytes();
            (*t.borrow_mut()).replace_chars(0, usize::MAX, &__s);
        };
    };
    if (*a.borrow()) != 0 {
        {
            let __s = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
            (*s.borrow_mut()).append_chars(&__s);
        };
    } else {
    };
    if !((*a.borrow()) != 0) {
    } else {
        {
            let __s = (Ptr::<i8>::from_string_literal(b"w")).to_c_bytes();
            (*t.borrow_mut()).append_chars(&__s);
        };
    };
    printf!(b"%s %s\n", s.decay(), t.decay());
    {
        let i: Value<i32> = Rc::new(RefCell::new(0));
        'loop_: while (*i.borrow()) < 4 {
            'for_body: {
                (*b.borrow_mut()) += *i.borrow();
            }
            if ((*i.borrow()) & 1) != 0 {
                (*i.borrow_mut()) += 1;
            } else {
                (*i.borrow_mut()) += 2;
            };
        }
    }
    if (*a.borrow()) != 0 {
        b.as_pointer()
    } else {
        a.as_pointer()
    }
    .write(40);
    if (*a.borrow()) != 0 {
        {
            (*b.borrow_mut()).postfix_inc();
            (*b.borrow_mut()) = { (*b.borrow()) * 2 }
        };
    } else {
    };
    printf!(b"%d %d\n", *a.borrow(), *b.borrow());
    P::operator_assign_1(
        LvalueRef::bind(if (*a.borrow()) != 0 {
            p.as_pointer()
        } else {
            q.as_pointer()
        }),
        77,
    );
    {
        if (*a.borrow()) != 0 {
            match ({ 3 }, b.as_pointer()) {
                (__tmp_1, __tmp_0) => {
                    __tmp_0.write(__tmp_1);
                    __tmp_0
                }
            }
        } else {
            match ({ 4 }, a.as_pointer()) {
                (__tmp_3, __tmp_2) => {
                    __tmp_2.write(__tmp_3);
                    __tmp_2
                }
            }
        }
        .with_mut(|__v| *__v = *__v + 2)
    };
    printf!(b"%d %d %d\n", { (*p.borrow()).v }, *a.borrow(), *b.borrow());
    0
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
}
