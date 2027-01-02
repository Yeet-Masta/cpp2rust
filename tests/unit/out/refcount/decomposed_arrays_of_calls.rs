extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static n_0: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static arr_1: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3])));
);
thread_local!(
    pub static strs_2: Value<Box<[Vec<i8>]>> = {
        let __static: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"a")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"b")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
        ])));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                strs_2.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn get_3() -> Ptr<i32> {
    (*n_0.with(Value::clone).borrow_mut()).prefix_inc();
    return arr_1.with(|v| v.decay());
}
pub fn gs_4() -> Ptr<Vec<i8>> {
    (*n_0.with(Value::clone).borrow_mut()).prefix_inc();
    return strs_2.with(|v| v.decay());
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(80)]
pub struct W {
    #[offset(0)]
    #[byte_size(12)]
    #[array_len(3)]
    pub v: Box<[i32]>,
    #[offset(16)]
    #[byte_size(64)]
    #[array_len(2)]
    pub s: Box<[Vec<i8>]>,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, v).write(Box::<[_]>::from([4, 5, 6]));
        field!(this, s).write(Box::<[_]>::from([
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"p")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
            {
                let mut __bytes = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
                __bytes.push(0);
                __bytes
            },
        ]));
    }
    pub fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        field!(this, v).write(Box::<[_]>::from(std::array::from_fn::<_, 3, _>(
            |__i: usize| (*_a0.upgrade().deref()).v[(__i) as usize],
        )));
        field!(this, s).write(Box::<[_]>::from(std::array::from_fn::<_, 2, _>(
            |__i: usize| index!(field!(_a0, s), __i).with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        )));
    }
}
pub fn gw_6() -> LvalueRef<W> {
    let _ = w_7.with(|_| ());
    (*n_0.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind(w_7.with(|v| v.as_pointer()));
}
thread_local!(
    static w_7: Value<W> = {
        let __static: Value<W> = Rc::new(RefCell::new({
            let __v: Value<W> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            W::constructor_1(__v.as_pointer());
            Rc::try_unwrap(__v).ok().unwrap().into_inner()
        }));
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                w_7.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
thread_local!(
    pub static k_8: Value<i32> = Rc::new(RefCell::new(0));
);
thread_local!(
    pub static m_9: Value<Box<[Box<[i32]>]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Box::<[_]>::from([1, 2]),
        Box::<[_]>::from([3, 4]),
    ])));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __decomp_10: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_0 = { get_3() };
        std::array::from_fn::<_, 3, _>(|__i: usize| (elem!(__tmp_0, __i).read()))
    })));
    printf!(
        b"%d %d\n",
        ((*__decomp_10.borrow())[(0) as usize] + (*__decomp_10.borrow())[(1) as usize])
            + (*__decomp_10.borrow())[(2) as usize],
        n_0.with(|rc| *rc.borrow())
    );
    let __decomp_11: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_1 = { gs_4() };
        std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*elem!(__tmp_1, __i).upgrade().deref()).clone()
        })
    })));
    let _dtor___decomp_11 = DestroyGuard::new(&__decomp_11);
    printf!(
        b"%s%s %d\n",
        __decomp_11.decay().offset(0).decay(),
        __decomp_11.decay().offset(1).decay(),
        n_0.with(|rc| *rc.borrow())
    );
    {
        let __s = (Ptr::<i8>::from_string_literal(b"z")).to_c_bytes();
        ((*__decomp_11.borrow_mut())[(0) as usize]).replace_chars(0, usize::MAX, &__s);
    };
    printf!(b"%s\n", strs_2.with(|v| v.decay()).offset(0).decay());
    let __decomp_12: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_2 = array_field_ptr!(({ gw_6() }).as_pointer(), v);
        std::array::from_fn::<_, 3, _>(|__i: usize| (elem!(__tmp_2, __i).read()))
    })));
    printf!(
        b"%d %d\n",
        ((*__decomp_12.borrow())[(0) as usize] + (*__decomp_12.borrow())[(1) as usize])
            + (*__decomp_12.borrow())[(2) as usize],
        n_0.with(|rc| *rc.borrow())
    );
    let __decomp_13: Value<Box<[Vec<i8>]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_3 = array_field_ptr!(({ gw_6() }).as_pointer(), s);
        std::array::from_fn::<_, 2, _>(|__i: usize| {
            (*elem!(__tmp_3, __i).upgrade().deref()).clone()
        })
    })));
    let _dtor___decomp_13 = DestroyGuard::new(&__decomp_13);
    printf!(
        b"%s%s %d\n",
        __decomp_13.decay().offset(0).decay(),
        __decomp_13.decay().offset(1).decay(),
        n_0.with(|rc| *rc.borrow())
    );
    let __decomp_14: Value<Box<[i32]>> = Rc::new(RefCell::new(Box::<[_]>::from({
        let __tmp_4 = m_9
            .with(|v| v.decay())
            .offset({ (*k_8.with(Value::clone).borrow_mut()).postfix_inc() })
            .decay();
        std::array::from_fn::<_, 2, _>(|__i: usize| (elem!(__tmp_4, __i).read()))
    })));
    printf!(
        b"%d %d %d\n",
        (*__decomp_14.borrow())[(0) as usize],
        (*__decomp_14.borrow())[(1) as usize],
        k_8.with(|rc| *rc.borrow())
    );
    let l: Value<FnPtr<fn() -> i32>> = Rc::new(RefCell::new(lambda!(
        {
            let arr2: Value<i32> = Rc::new(RefCell::new(1));
            #[move_constructor(W::constructor_4)]
            let w: Value<W> = Rc::new(RefCell::new(
                (*({ gw_6() }).as_pointer().upgrade().deref()).clone(),
            ));
        },
        || -> i32 {
            return (array_elem!(w.as_pointer(), v, 0).read()) + (*arr2.borrow());
        }
    )));
    let _dtor_l = DestroyGuard::new(&l);
    printf!(
        b"%d %d\n",
        { (*l.borrow()).call() },
        n_0.with(|rc| *rc.borrow())
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = n_0.with(|_| ());
    let _ = arr_1.with(|_| ());
    let _ = strs_2.with(|_| ());
    let _ = k_8.with(|_| ());
    let _ = m_9.with(|_| ());
}
