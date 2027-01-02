extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub trait Shape {
    fn scale(&mut self, k: i32);
    fn area(&self) -> i32;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Square {
    #[offset(8)]
    pub s: i32,
}
impl Square {
    pub fn twice(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            (|__a0| this.with_mut(|__s| __s.scale(__a0)))(2)
        };
        {
            (|__a0| this.with_mut(|__s| __s.scale(__a0)))(2)
        };
    }
    pub fn self_(this: LvalueRef<Self>) -> Ptr<Square> {
        let this = this.as_pointer();
        return (this).clone();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(1);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct Counter {
    #[offset(8)]
    pub n: i32,
}
impl Counter {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, n).write(0);
    }
}
pub fn grow_0(mut s: Ptr<Square>, mut k: i32) -> i32 {
    {
        (|__a0| s.with_mut(|__s| __s.scale(__a0)))(k)
    };
    return k + 1;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        (|__a0| {
            ({
                let __p = Ptr::alloc(<Square as ZeroInitialization>::zero_init());
                Square::constructor_1(__p.clone());
                __p
            })
            .with_mut(|__s| __s.scale(__a0))
        })(2)
    };
    let mut b: Ptr<Square> = {
        let __p = Ptr::alloc(<Square as ZeroInitialization>::zero_init());
        Square::constructor_1(__p.clone());
        __p
    };
    {
        (|__a0| b.with_mut(|__s| __s.scale(__a0)))(3)
    };
    {
        (|__a0| b.with_mut(|__s| __s.scale(__a0)))(2)
    };
    {
        Square::twice(LvalueRef::bind((b).clone()))
    };
    {
        ({
            let __p = { Square::self_(LvalueRef::bind((b).clone())) };
            move |__a0| __p.with_mut(|__s| __s.scale(__a0))
        })({ grow_0((b).clone(), 2) })
    };
    printf!(b"%d %d\n", field!(b, s).read(), {
        (*b.upgrade().deref()).area()
    });
    object!(l, Square::constructor_1());
    {
        (*l.borrow_mut()).scale(2)
    };
    {
        grow_0(l.as_pointer(), 3)
    };
    {
        (|__a0| (l.as_pointer()).with_mut(|__s| __s.scale(__a0)))(1)
    };
    let mut shape: PtrDyn<dyn Shape> = (l.as_pointer()).to_dyn::<dyn Shape>(|w| w);
    {
        (*shape.upgrade().deref_mut()).scale(2)
    };
    printf!(b"%d %d\n", { { (*l.borrow()).area() } }, {
        (*shape.upgrade().deref()).area()
    });
    let counters: Value<Box<[Counter]>> = Rc::new(RefCell::new(
        (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
    ));
    for __tmp_0 in 0..2 {
        Counter::constructor_1(counters.as_pointer().decay().offset(__tmp_0));
    }
    {
        (*counters.borrow_mut())[(1) as usize].scale(1)
    };
    let mut c: Ptr<Counter> = counters.decay();
    {
        (|__a0| elem!(c, 1).with_mut(|__s| __s.scale(__a0)))(1)
    };
    {
        ({
            let __p = (*c.prefix_inc()).clone();
            move |__a0| __p.with_mut(|__s| __s.scale(__a0))
        })(1)
    };
    {
        (|__a0| (c.offset(-((1) as isize))).with_mut(|__s| __s.scale(__a0)))(1)
    };
    {
        temporary!(__tmp_1: Value<Counter > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            (|__a0| {
                (temporary!(__tmp_1, Counter::constructor_1(__tmp_1.as_pointer())))
                    .with_mut(|__s| __s.scale(__a0))
            })(2)
        }
    };
    printf!(b"%d %d\n", { (*counters.borrow())[(0) as usize].n }, {
        (*counters.borrow())[(1) as usize].n
    });
    0
}
impl Shape for Counter {
    fn scale(&mut self, mut _a0: i32) {
        self.n.prefix_inc();
        {
            self.area()
        };
    }
    fn area(&self) -> i32 {
        return { self.n };
    }
}
impl Shape for Square {
    fn scale(&mut self, mut k: i32) {
        self.s *= k;
    }
    fn area(&self) -> i32 {
        return { self.s } * { self.s };
    }
}
pub fn __cpp2rust_init_globals() {}
