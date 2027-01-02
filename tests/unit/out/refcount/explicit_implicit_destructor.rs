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
#[derive(CppRecord)]
#[byte_size(8)]
pub struct N {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl N {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut q: Ptr<i32>) {
        field!(this, p).write((q).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<N>) {
        let o = o.as_pointer();
        field!(this, p).write(field!(o, p).cloned());
        field!(o, p).write(Ptr::<i32>::null());
    }
}
impl Destructible for N {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(field!(this, p).cloned()).is_null() {
            field!(this, p).cloned().with_mut(|__v| __v.postfix_inc());
        }
    }
}
impl Default for N {
    fn default() -> Self {
        {
            N {
                p: Ptr::<i32>::null(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(24)]
pub struct W {
    #[offset(0)]
    #[byte_size(8)]
    pub a: N,
    #[offset(8)]
    pub x: i32,
    #[offset(16)]
    #[byte_size(8)]
    pub b: N,
}
impl W {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<W>) {
        let _a0 = _a0.as_pointer();
        N::constructor_3(field_ptr!(this, a), RvalueRef::bind(field_ptr!(_a0, a)));
        field!(this, x).write({ (*_a0.upgrade().deref()).x });
        N::constructor_3(field_ptr!(this, b), RvalueRef::bind(field_ptr!(_a0, b)));
    }
}
impl Default for W {
    fn default() -> Self {
        {
            W {
                a: <N>::default(),
                x: 3,
                b: <N>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct V {
    #[offset(0)]
    #[byte_size(24)]
    pub __base: W,
    #[offset(24)]
    #[byte_size(8)]
    pub c: N,
}
impl V {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<V>) {
        let _a0 = _a0.as_pointer();
        W::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        N::constructor_3(field_ptr!(this, c), RvalueRef::bind(field_ptr!(_a0, c)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for V {
    fn default() -> Self {
        {
            V {
                __base: <W>::default(),
                c: <N>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_W_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<W>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_W_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn add(this: LvalueRef<Self>) -> Ptr<W> {
        let this = this.as_pointer();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<W>();
            (__p.clone()).write(<W>::default());
            __p
        };
    }
    pub fn pop(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        Destructible::destroy(ReferenceBinding::bind_lvalue(
            field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.prefix_dec().clone())) as isize),
        ));
    }
    pub fn last(this: LvalueRef<Const<Self>>) -> Ptr<W> {
        let this = this.const_cast();
        return field!(this, a)
            .cloned()
            .offset((field!(this, n).read() - 1) as isize);
    }
    pub fn get(this: LvalueRef<Self>, mut out: Ptr<Ptr<W>>) {
        let this = this.as_pointer();
        out.write(
            field!(this, a)
                .cloned()
                .offset((field!(this, n).read() - 1) as isize),
        );
    }
}
impl Destructible for Vec_W_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<W> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(p.postfix_dec()));
                }
                i.postfix_dec();
            }
        }
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
}
impl Default for Vec_W_ {
    fn default() -> Self {
        {
            Vec_W_ {
                a: libcc2rs::c_malloc((8_usize).wrapping_mul(24usize as usize))
                    .reinterpret_cast::<W>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_V_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<V>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_V_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn add(this: LvalueRef<Self>) -> Ptr<V> {
        let this = this.as_pointer();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<V>();
            (__p.clone()).write(<V>::default());
            __p
        };
    }
}
impl Destructible for Vec_V_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<V> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(p.postfix_dec()));
                }
                i.postfix_dec();
            }
        }
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
}
impl Default for Vec_V_ {
    fn default() -> Self {
        {
            Vec_V_ {
                a: libcc2rs::c_malloc((8_usize).wrapping_mul(32usize as usize))
                    .reinterpret_cast::<V>(),
                n: 0,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Vec_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub a: Ptr<i32>,
    #[offset(8)]
    pub n: i32,
}
impl Vec_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn add(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        return {
            let __p = ((field!(this, a)
                .cloned()
                .offset((field!(this, n).with_mut(|__v| __v.postfix_inc())) as isize))
            .to_any())
            .reinterpret_cast::<i32>();
            (__p.clone()).write(0_i32);
            __p
        };
    }
    pub fn get(this: LvalueRef<Self>, mut out: Ptr<Ptr<i32>>) {
        let this = this.as_pointer();
        out.write(
            field!(this, a)
                .cloned()
                .offset((field!(this, n).read() - 1) as isize),
        );
    }
}
impl Destructible for Vec_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(this, a)
            .cloned()
            .offset((field!(this, n).read()) as isize)
            .offset(-((1) as isize));
        {
            let mut i: i32 = field!(this, n).read();
            'loop_: while i != 0 {
                'for_body: {
                    _ = p.postfix_dec();
                }
                i.postfix_dec();
            }
        }
        libcc2rs::c_free((field!(this, a).cloned()).to_any());
    }
}
impl Default for Vec_int_ {
    fn default() -> Self {
        {
            Vec_int_ {
                a: libcc2rs::c_malloc(
                    (8_usize).wrapping_mul(::std::mem::size_of::<i32>() as usize),
                )
                .reinterpret_cast::<i32>(),
                n: 0,
            }
        }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let c: Value<i32> = Rc::new(RefCell::new(0));
    {
        let v: Value<Vec_W_> = Rc::new(RefCell::new(<Vec_W_>::default()));
        let _dtor_v = DestroyGuard::new(&v);
        let __rhs = c.as_pointer();
        field!(
            field!({ Vec_W_::add(LvalueRef::bind(v.as_pointer()),) }, a),
            p
        )
        .write(__rhs);
        let __rhs = c.as_pointer();
        field!(
            field!({ Vec_W_::add(LvalueRef::bind(v.as_pointer()),) }, b),
            p
        )
        .write(__rhs);
        let w: Value<Ptr<W>> = Rc::new(RefCell::new(Ptr::<W>::null()));
        {
            Vec_W_::get(LvalueRef::bind(v.as_pointer()), w.as_pointer())
        };
        printf!(
            b"%d %d\n",
            { field!(*w.borrow(), x).read() },
            field!({ Vec_W_::last(LvalueRef::bind(v.as_pointer()),) }, x).read()
        );
        {
            Vec_W_::pop(LvalueRef::bind(v.as_pointer()))
        };
        printf!(b"%d\n", *c.borrow());
    }
    printf!(b"%d\n", *c.borrow());
    {
        let v: Value<Vec_V_> = Rc::new(RefCell::new(<Vec_V_>::default()));
        let _dtor_v = DestroyGuard::new(&v);
        let mut q: Ptr<V> = { Vec_V_::add(LvalueRef::bind(v.as_pointer())) };
        let __rhs = {
            let __rhs = {
                field!(field!(q, c), p).write(c.as_pointer());
                field!(field!(q, c), p).cloned()
            };
            field!(field!(field!(q, __base), b), p).write(__rhs);
            field!(field!(field!(q, __base), b), p).cloned()
        };
        field!(field!(field!(q, __base), a), p).write(__rhs);
    }
    printf!(b"%d\n", *c.borrow());
    let i: Value<Vec_int_> = Rc::new(RefCell::new(<Vec_int_>::default()));
    let _dtor_i = DestroyGuard::new(&i);
    ({ Vec_int_::add(LvalueRef::bind(i.as_pointer())) }).write(4);
    let r: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    {
        Vec_int_::get(LvalueRef::bind(i.as_pointer()), r.as_pointer())
    };
    printf!(b"%d\n", (*r.borrow()).read());
    0
}
pub fn __cpp2rust_init_globals() {}
