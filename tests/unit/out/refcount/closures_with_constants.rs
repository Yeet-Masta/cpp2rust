extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct T {
    #[offset(0)]
    pub n: i32,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut n: i32) {
        field!(this, n).write(n);
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, n).write(field!(o, n).read());
        printf!(b"copy ");
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, n).write(field!(o, n).read());
        field!(o, n).write(0);
        printf!(b"move ");
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(c, T::constructor_1(4));
    object!(m, T::constructor_1(5));
    let f: Value<FnPtr<fn()>> = Rc::new(RefCell::new(lambda!(
        {
            #[copy_constructor(T::constructor_2)]
            let c: Value<T> = Rc::new(RefCell::new({
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_2(__v.as_pointer(), LvalueRef::bind(c.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
            #[copy_constructor(T::constructor_2)]
            #[move_constructor(T::constructor_3)]
            let m: Value<T> = Rc::new(RefCell::new({
                let __v: Value<T> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                T::constructor_2(__v.as_pointer(), LvalueRef::bind(m.as_pointer()));
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            }));
        },
        || {
            printf!(b"%d %d\n", { (*c.borrow()).n }, { (*m.borrow()).n });
        }
    )));
    printf!(b"\n");
    {
        (*f.borrow()).call()
    };
    let g: Value<FnPtr<fn()>> = Rc::new(RefCell::new((*f.borrow()).move_from()));
    printf!(b"\n");
    {
        (*f.borrow()).call()
    };
    {
        (*g.borrow()).call()
    };
    0
}
pub fn __cpp2rust_init_globals() {}
