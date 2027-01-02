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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Id {
    #[offset(0)]
    pub v: u32,
}
impl Id {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut x: u32) {
        field!(this, v).write(x);
    }
}
impl Default for Id {
    fn default() -> Self {
        { Id { v: 0_u32 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(40)]
pub struct Res {
    #[offset(0)]
    #[byte_size(4)]
    pub id: Id,
    #[offset(8)]
    #[byte_size(32)]
    pub name: Vec<i8>,
}
impl Res {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Res>) {
        let _a0 = _a0.as_pointer();
        field!(this, id).write({ (*_a0.upgrade().deref()).id });
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, id).write(<Id>::default());
        field!(this, name).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, MoveAssignable)]
#[byte_size(16)]
pub struct Vec_Res_ {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<Res>,
    #[offset(8)]
    pub size: usize,
}
impl Vec_Res_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Vec_Res_>>) {
        let o = o.const_cast();
        this.write(<Vec_Res_>::default());
        assign!(*this = o);
    }
    pub fn make(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let __rhs = libcc2rs::c_malloc((n as u64).wrapping_mul(40usize as u64) as usize)
            .reinterpret_cast::<Res>();
        field!(this, ptr).write(__rhs);
        {
            let mut i: usize = 0_usize;
            'loop_: while i < n {
                'for_body: {
                    {
                        let __p = ((field!(this, ptr).cloned().offset((i) as isize)).to_any())
                            .reinterpret_cast::<Res>();
                        Res::constructor_1(__p.clone());
                        __p
                    };
                }
                i.prefix_inc();
            }
        }
        field!(this, size).write(n);
    }
}
impl CopyAssignable for Vec_Res_ {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<Vec_Res_>>) -> LvalueRef<Vec_Res_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        if this == (o) {
            return LvalueRef::bind((this).clone());
        }
        let __rhs = libcc2rs::c_malloc(
            (field!(o, size).read() as u64).wrapping_mul(40usize as u64) as usize,
        )
        .reinterpret_cast::<Res>();
        field!(this, ptr).write(__rhs);
        {
            let mut i: usize = 0_usize;
            'loop_: while { i } < { field!(o, size).read() } {
                'for_body: {
                    {
                        let __p = ((field!(this, ptr).cloned().offset((i) as isize)).to_any())
                            .reinterpret_cast::<Res>();
                        (__p.clone()).write({
                            (*elem!(field!(o, ptr).cloned(), i).upgrade().deref()).clone()
                        });
                        __p
                    };
                }
                i.postfix_inc();
            }
        }
        field!(this, size).write(field!(o, size).read());
        return LvalueRef::bind((this).clone());
    }
}
impl Destructible for Vec_Res_ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            let mut i: usize = 0_usize;
            'loop_: while i < field!(this, size).read() {
                'for_body: {
                    Destructible::destroy(ReferenceBinding::bind_lvalue(
                        field!(this, ptr).cloned().offset((i) as isize),
                    ));
                }
                i.postfix_inc();
            }
        }
        libcc2rs::c_free((field!(this, ptr).cloned()).to_any());
    }
}
impl Default for Vec_Res_ {
    fn default() -> Self {
        {
            Vec_Res_ {
                ptr: Ptr::<Res>::null(),
                size: 0_usize,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Slice {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<Res>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Copier_Res_ {
    #[offset(0)]
    #[byte_size(8)]
    pub ptr: Ptr<Res>,
}
impl Copier_Res_ {
    pub fn copy(this: LvalueRef<Self>, o: LvalueRef<Const<Copier_Res_>>, mut i: i32) -> Ptr<Res> {
        let this = this.as_pointer();
        let o = o.const_cast();
        return Ptr::alloc((*elem!(field!(o, ptr).cloned(), i).upgrade().deref()).clone());
    }
    pub fn copy2(this: LvalueRef<Self>, mut p: Ptr<Res>) -> Ptr<Res> {
        let this = this.as_pointer();
        return Ptr::alloc((*p.upgrade().deref()).clone());
    }
}
pub fn c1_2(o: LvalueRef<Const<Slice>>, mut i: i32) -> Ptr<Res> {
    let o = o.const_cast();
    return Ptr::alloc((*elem!(field!(o, ptr).cloned(), i).upgrade().deref()).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let r: Value<Box<[Res]>> = Rc::new(RefCell::new(
            (0..2).map(|_| ZeroInitialization::zero_init()).collect(),
        ));
        for __tmp_0 in 0..2 {
            Res::constructor_1(r.as_pointer().decay().offset(__tmp_0));
        }
        let _dtor_r = DestroyGuard::new(&r);
        {
            let __s = (Ptr::<i8>::from_string_literal(b"q")).to_c_bytes();
            ((*r.borrow_mut())[(1) as usize].name).replace_chars(0, usize::MAX, &__s);
        };
        let v: Value<Slice> = Rc::new(RefCell::new(Slice { ptr: r.decay() }));
        let t: Value<Copier_Res_> = Rc::new(RefCell::new(Copier_Res_ { ptr: r.decay() }));
        let mut a: Ptr<Res> = { c1_2(LvalueRef::bind(v.as_pointer()), 1) };
        let mut b: Ptr<Res> = {
            Copier_Res_::copy(
                LvalueRef::bind(t.as_pointer()),
                LvalueRef::bind(t.as_pointer()),
                1,
            )
        };
        let mut c: Ptr<Res> = {
            Copier_Res_::copy2(
                LvalueRef::bind(t.as_pointer()),
                r.decay().offset((1) as isize),
            )
        };
        printf!(
            b"%s%s%s\n",
            field_ref!(a, name).decay(),
            field_ref!(b, name).decay(),
            field_ref!(c, name).decay()
        );
        {
            let __p = (a).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        {
            let __p = (b).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
        {
            let __p = (c).clone();
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
    let a: Value<Vec_Res_> = Rc::new(RefCell::new(<Vec_Res_>::default()));
    let _dtor_a = DestroyGuard::new(&a);
    {
        Vec_Res_::make(LvalueRef::bind(a.as_pointer()), 2_usize)
    };
    {
        let __s = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
        field!(elem!({ (*a.borrow()).ptr.clone() }, 0), name)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    {
        let __s = (Ptr::<i8>::from_string_literal(b"yy")).to_c_bytes();
        field!(elem!({ (*a.borrow()).ptr.clone() }, 1), name)
            .with_mut(|__v: &mut Vec<i8>| __v.replace_chars(0, usize::MAX, &__s));
    };
    field!(field!(elem!({ (*a.borrow()).ptr.clone() }, 1), id), v).write(4_u32);
    object!(b, Vec_Res_::constructor_2(LvalueRef::bind(a.as_pointer())));
    {
        let __s = (Ptr::<i8>::from_string_literal(b"!")).to_c_bytes();
        field!(elem!({ (*b.borrow()).ptr.clone() }, 0), name)
            .with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
    };
    printf!(
        b"%s %s %s %u\n",
        field_ref!({ (*a.borrow()).ptr.clone() }.offset((0) as isize), name).decay(),
        field_ref!({ (*b.borrow()).ptr.clone() }.offset((0) as isize), name).decay(),
        field_ref!({ (*b.borrow()).ptr.clone() }.offset((1) as isize), name).decay(),
        field!(field!(elem!({ (*b.borrow()).ptr.clone() }, 1), id), v).read()
    );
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
