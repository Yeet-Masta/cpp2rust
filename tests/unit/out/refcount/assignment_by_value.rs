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
pub struct H_long_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i64>,
}
impl H_long_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i64>) {
        field!(this, p).write((p).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<H_long_>) {
        let o = o.as_pointer();
        field!(this, p).write({ temporary!(__tmp_0: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_0 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_0 ( LvalueRef ::bind ( field_ptr!(o , p) ) , RvalueRef ::bind ( __tmp_0.as_pointer() ) , ) } ) } );
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<H_long_>) -> LvalueRef<H_long_> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, p)).bind_lvalue(),
            (field_ptr!(o, p)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for H_long_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.p.clone())).is_null() {
            printf!(b"~%d ", ((this.with(|__s| __s.p.clone()).read()) as i32));
            this.with(|__s| __s.p.clone()).delete();
        }
    }
}
impl MoveAssignable for H_long_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            H_long_::constructor_3(RvalueRef::bind(src.as_pointer()))
        );
        H_long_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct H_int_ {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl H_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, p).write((p).clone());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<H_int_>) {
        let o = o.as_pointer();
        field!(this, p).write({ temporary!(__tmp_1: Value<AnyPtr > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));( { temporary!(__tmp_1 = Rc::new(RefCell::new(Ptr::<()>::null().to_any() ))); exchange_1 ( LvalueRef ::bind ( field_ptr!(o , p) ) , RvalueRef ::bind ( __tmp_1.as_pointer() ) , ) } ) } );
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<H_int_>) -> LvalueRef<H_int_> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, p)).bind_lvalue(),
            (field_ptr!(o, p)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for H_int_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !(this.with(|__s| __s.p.clone())).is_null() {
            printf!(b"~%d ", ((this.with(|__s| __s.p.clone()).read()) as i32));
            this.with(|__s| __s.p.clone()).delete();
        }
    }
}
impl MoveAssignable for H_int_ {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(
            __o,
            H_int_::constructor_3(RvalueRef::bind(src.as_pointer()))
        );
        H_int_::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct C {
    #[offset(0)]
    #[byte_size(8)]
    pub p: Ptr<i32>,
}
impl C {
    pub fn constructor_1(this: Ptr<Self>, mut v: i32) {
        field!(this, p).write(Ptr::alloc(v));
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<C>>) {
        let o = o.const_cast();
        field!(this, p).write(Ptr::alloc(((o.with(|__s| __s.p.clone()).read()) + 100)));
    }
    pub fn copy_assign(this: LvalueRef<Self>, o: ParameterObject<C>) -> LvalueRef<C> {
        let o = o.as_pointer();
        let this = this.as_pointer();
        swap(
            (field_ptr!(this, p)).bind_lvalue(),
            (field_ptr!(o, p)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for C {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"~%d ", (this.with(|__s| __s.p.clone()).read()));
        this.with(|__s| __s.p.clone()).delete();
    }
}
impl CopyAssignable for C {
    fn copy_assign(this: LvalueRef<Self>, src: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        object!(__o, C::constructor_2(LvalueRef::bind(src.const_cast())));
        C::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
impl MoveAssignable for C {
    fn move_assign(this: LvalueRef<Self>, src: RvalueRef<Self>) -> LvalueRef<Self> {
        object!(__o, C::constructor_2(LvalueRef::bind(src.as_pointer())));
        C::copy_assign(
            this.clone(),
            ParameterObject::bind(Ptr::clone(&__o.as_pointer())),
        );
        this
    }
}
#[derive(TypeTraits, CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub h: H_long_,
    #[offset(8)]
    #[byte_size(8)]
    pub c: C,
}
impl Holder {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        H_long_::constructor_3(field_ptr!(this, h), RvalueRef::bind(field_ptr!(_a0, h)));
        C::constructor_2(field_ptr!(this, c), LvalueRef::bind(field_ptr!(_a0, c)));
    }
}
pub fn make_2(__return: Ptr<H_long_>, mut v: i64) {
    H_long_::constructor_1(__return.clone(), Ptr::alloc(v));
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(a, H_int_::constructor_1(Ptr::alloc(1)));
    object!(b, H_int_::constructor_1(Ptr::alloc(2)));
    {
        temporary!(__tmp_2: Value<H_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_2,
                H_int_::constructor_3(__tmp_2.as_pointer(), RvalueRef::bind(b.as_pointer()))
            );
            H_int_::copy_assign(
                LvalueRef::bind(a.as_pointer()),
                ParameterObject::bind(__tmp_2.as_pointer()),
            )
        })
    };
    printf!(
        b"%d %d\n",
        ({ (*a.borrow()).p.clone() }.read()),
        ((({ (*b.borrow()).p.clone() }).is_null()) as i32)
    );
    {
        temporary!(__tmp_3: Value<H_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_3,
                H_int_::constructor_1(__tmp_3.as_pointer(), Ptr::alloc(3))
            );
            H_int_::copy_assign(
                LvalueRef::bind(a.as_pointer()),
                ParameterObject::bind(__tmp_3.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", ({ (*a.borrow()).p.clone() }.read()));
    object!(x, (Holder), |x| {
        ({ make_2(field_ptr!(x.clone(), h), 5_i64) });
        C::constructor_1(field_ptr!(x.clone(), c), 6);
    });
    object!(y, (Holder), |y| {
        ({ make_2(field_ptr!(y.clone(), h), 7_i64) });
        C::constructor_1(field_ptr!(y.clone(), c), 8);
    });
    assign!(x = RvalueRef(y));
    printf!(
        b"%ld %d %d\n",
        ({ (*x.borrow()).h.p.clone() }.read()),
        ({ (*x.borrow()).c.p.clone() }.read()),
        ((({ (*y.borrow()).h.p.clone() }).is_null()) as i32)
    );
    object!(c, C::constructor_1(9));
    object!(d, C::constructor_1(10));
    {
        temporary!(__tmp_4: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_4,
                C::constructor_2(__tmp_4.as_pointer(), LvalueRef::bind(d.as_pointer()))
            );
            C::copy_assign(
                LvalueRef::bind(c.as_pointer()),
                ParameterObject::bind(__tmp_4.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", ({ (*c.borrow()).p.clone() }.read()));
    {
        temporary!(__tmp_5: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(
                __tmp_5,
                C::constructor_2(__tmp_5.as_pointer(), LvalueRef::bind(d.as_pointer()))
            );
            C::copy_assign(
                LvalueRef::bind(c.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", ({ (*c.borrow()).p.clone() }.read()));
    {
        temporary!(__tmp_6: Value<C > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_6, C::constructor_1(__tmp_6.as_pointer(), 11));
            C::copy_assign(
                LvalueRef::bind(c.as_pointer()),
                ParameterObject::bind(__tmp_6.as_pointer()),
            )
        })
    };
    printf!(b"%d\n", ({ (*c.borrow()).p.clone() }.read()));
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Unused_int_ {
    #[offset(0)]
    pub t: i32,
}
impl Unused_int_ {
    pub fn constructor_1(this: Ptr<Self>, mut t: i32) {
        field!(this, t).write(t);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Unused_int_>) {
        let _a0 = _a0.as_pointer();
        field!(this, t).write({ (*_a0.upgrade().deref()).t });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct Un {
    #[offset(0)]
    #[byte_size(4)]
    pub a: Unused_int_,
}
impl Un {
    pub fn g(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return this.with(|__s| __s.a.t);
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Un>) {
        let _a0 = _a0.as_pointer();
        Unused_int_::constructor_3(field_ptr!(this, a), RvalueRef::bind(field_ptr!(_a0, a)));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Unused_int_::constructor_1(field_ptr!(this, a), 3);
    }
}
libcc2rs::shared_static!(
    pub static un_3: Value<Un> = Rc::new(RefCell::new({
        let __v: Value<Un> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        Un::constructor_1(__v.as_pointer());
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    }));
);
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
pub fn exchange_0(object: LvalueRef<Ptr<i64>>, value: RvalueRef<AnyPtr>) -> Ptr<i64> {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: Ptr<i64> = (object.read());
    object.write(Ptr::<i64>::null());
    return old;
}
pub fn exchange_1(object: LvalueRef<Ptr<i32>>, value: RvalueRef<AnyPtr>) -> Ptr<i32> {
    let object = object.as_pointer();
    let value = value.as_pointer();
    let mut old: Ptr<i32> = (object.read());
    object.write(Ptr::<i32>::null());
    return old;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = un_3.with(|_| ());
}
