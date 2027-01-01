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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct P_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub v: Ptr<i32>,
}
impl P_int_ {
    pub fn set(this: LvalueRef<Const<Self>>, mut o: Ptr<i32>, mut n: Ptr<i32>) -> bool {
        let this = this.const_cast();
        let mut p: Ptr<AnyPtr> = (field_ptr!(this, v)).reinterpret_cast::<AnyPtr>();
        if { p.read() } != { (o).to_any() } {
            return false;
        }
        (field_ptr!(this, v))
            .reinterpret_cast::<AnyPtr>()
            .write((n).to_any());
        return true;
    }
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(this, v).cloned();
    }
    pub fn clear(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        (field_ptr!(this, v))
            .reinterpret_cast::<AnyPtr>()
            .write(AnyPtr::default());
        (field_ptr!(this, v)).write(Ptr::<i32>::null());
        (field_ptr!(this, v))
            .reinterpret_cast::<Ptr<i32>>()
            .write(Ptr::<i32>::null());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for P_int_ {
    fn default() -> Self {
        {
            P_int_ {
                v: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Q {
    #[offset(0)]
    pub n: i32,
    #[offset(4)]
    pub k: i32,
}
impl Q {
    pub fn inc(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        (field_ptr!(this, n)).reinterpret_cast::<u32>().write({
            ((field_ptr!(this, n)).reinterpret_cast::<u32>().read()).wrapping_add(2_u32)
        });
        {
            (field_ptr!(this, n)).with_mut(|__v| *__v = *__v + 1)
        };
        (field_ptr!(this, n))
            .reinterpret_cast::<i32>()
            .with_mut(|__v| {
                __v.prefix_inc();
            });
        field!(this, k).write(9);
        (field_ptr!(this, n)).reinterpret_cast::<i8>().write(7_i8);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Q {
    fn default() -> Self {
        { Q { n: 1, k: 2 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct R_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub v: Ptr<i32>,
    #[offset(8)]
    pub k: i32,
}
impl R_int_ {
    pub fn cas(this: LvalueRef<Const<Self>>, mut o: Ptr<i32>, mut n: Ptr<i32>) -> bool {
        let this = this.const_cast();
        return if { o } == { field!(this, v).cloned() } {
            {
                (field_ptr!(this, v))
                    .reinterpret_cast::<AnyPtr>()
                    .write((n).to_any());
                true
            }
        } else {
            false
        };
    }
    pub fn set(this: LvalueRef<Const<Self>>, mut n: Ptr<i32>) {
        let this = this.const_cast();
        (field_ptr!(this, v))
            .reinterpret_cast::<Ptr<i32>>()
            .write((n).clone());
        (field_ptr!(this, k)).reinterpret_cast::<i32>().write(5);
        (field_ptr!(this, k)).reinterpret_cast::<u32>().write({
            ((field_ptr!(this, k)).reinterpret_cast::<u32>().read()).wrapping_add(1_u32)
        });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for R_int_ {
    fn default() -> Self {
        {
            R_int_ {
                v: Ptr::<i32>::null(),
                k: 1,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let rr: Value<R_int_> = Rc::new(RefCell::new(<R_int_>::default()));
    printf!(
        b"%d %d\n",
        ({
            R_int_::cas(
                LvalueRef::bind(rr.as_pointer()),
                Ptr::<i32>::null(),
                z_0.with(|v| v.as_pointer()),
            )
        }) as i32,
        { (*rr.borrow()).v.clone() }.read()
    );
    {
        R_int_::set(LvalueRef::bind(rr.as_pointer()), Ptr::<i32>::null())
    };
    printf!(
        b"%d %d\n",
        (({ (*rr.borrow()).v.clone() }).is_null()) as i32,
        { (*rr.borrow()).k }
    );
    let a: Value<i32> = Rc::new(RefCell::new(1));
    let b: Value<i32> = Rc::new(RefCell::new(2));
    let p: Value<P_int_> = Rc::new(RefCell::new(<P_int_>::default()));
    printf!(
        b"%d\n",
        ({
            P_int_::set(
                LvalueRef::bind(p.as_pointer()),
                Ptr::<i32>::null(),
                a.as_pointer(),
            )
        }) as i32
    );
    printf!(
        b"%d %d\n",
        ({ P_int_::get(LvalueRef::bind(p.as_pointer()),) }).read(),
        ({
            P_int_::set(
                LvalueRef::bind(p.as_pointer()),
                b.as_pointer(),
                a.as_pointer(),
            )
        }) as i32
    );
    {
        P_int_::clear(LvalueRef::bind(p.as_pointer()))
    };
    printf!(
        b"%d\n",
        (({ P_int_::get(LvalueRef::bind(p.as_pointer()),) }).is_null()) as i32
    );
    let q: Value<Q> = Rc::new(RefCell::new(<Q>::default()));
    let r: Ptr<Q> = q.as_pointer();
    {
        Q::inc(LvalueRef::bind((r).clone()))
    };
    printf!(b"%d %d\n", { (*q.borrow()).n }, { (*q.borrow()).k });
    0
}
thread_local!(
    static z_0: Value<i32> = Rc::new(RefCell::new(3));
);
pub fn __cpp2rust_init_globals() {}
