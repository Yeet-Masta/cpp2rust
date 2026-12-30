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
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct A {
    #[offset(0)]
    pub k: i32,
}
impl A {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Destructible for A {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~A%d ", this.with(|__s| __s.k));
    }
}
impl Default for A {
    fn default() -> Self {
        { A { k: 1 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let p: Value<UniquePtr<A>> =
        Rc::new(RefCell::new(UniquePtr::new((Ptr::alloc(<A>::default())))));
    let _dtor_p = DestroyGuard::new(&p);
    let q: Value<UniquePtr<A>> = Rc::new(RefCell::new(UniquePtr::<A>::make(())));
    let _dtor_q = DestroyGuard::new(&q);
    field!(({ (*q.borrow()).get() }), k).write(2);
    {
        let __p = (*q.borrow_mut()).release();
        UniquePtr::reset((p.as_pointer()).bind_lvalue(), __p);
    };
    printf!(b"%d\n", ({ (*p.borrow()).get() }).with(|__s| __s.k));
    {
        let r: Value<Option<Value<Box<[i32]>>>> = Rc::new(RefCell::new(
            (Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())).to_owned_opt(),
        ));
        let _dtor_r = DestroyGuard::new(&r);
        ({ (*r.borrow()).decay().offset((1_usize)) }).write(4);
        printf!(
            b"%d\n",
            (({ (*r.borrow()).decay().offset((1_usize)) }).read())
        );
    }
    let mut a: Ptr<A> =
        Ptr::alloc_array((0..2_usize).map(|_| <A>::default()).collect::<Box<[A]>>());
    {
        let __p = a;
        if !__p.is_null() {
            for __i in (0..__p.len()).rev() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.offset(__i as isize)));
            }
            __p.delete();
        }
    };
    printf!(b"\n");
    0
}
pub struct OrphanRuleMarker;
impl ConstructibleFrom<(), OrphanRuleMarker> for A {
    fn construct_from(p: Ptr<Self>, __args: ()) {
        let () = __args;
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            (__p.clone()).write(<Self>::default());
            __p
        });
    }
}
pub fn __cpp2rust_init_globals() {}
