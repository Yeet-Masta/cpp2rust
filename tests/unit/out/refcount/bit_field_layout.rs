extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub type Color = u32;
pub const Color_RED: Color = 0;
pub const Color_GREEN: Color = 1;
pub const Color_BLUE: Color = 2;
pub type Kind = u8;
pub const Kind_A: Kind = 0;
pub const Kind_B: Kind = 1;
pub const Kind_C: Kind = 2;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Flags {
    #[offset(0)]
    #[bits(0, 1)]
    pub on: bool,
    #[offset(0)]
    #[bits(1, 3)]
    pub color: Color,
    #[offset(0)]
    #[bits(4, 2)]
    #[byte_size(1)]
    pub kind: Kind,
    #[offset(0)]
    #[bits(6, 5)]
    pub s: i32,
    #[offset(1)]
    #[bits(14, 9)]
    pub t: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(6)]
pub struct Header {
    #[offset(0)]
    #[bits(0, 4)]
    pub ihl: u8,
    #[offset(0)]
    #[bits(4, 4)]
    pub version: u8,
    #[offset(1)]
    pub tos: u8,
    #[offset(2)]
    pub len: u16,
    #[offset(4)]
    #[bits(32, 13)]
    pub off: u16,
    #[offset(5)]
    #[bits(45, 3)]
    pub flags: u16,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Mixed {
    #[offset(0)]
    pub c: i8,
    #[offset(1)]
    #[bits(8, 3)]
    pub a: u32,
    #[offset(2)]
    pub s: i16,
    #[offset(8)]
    #[bits(64, 40)]
    pub big: i64,
    #[offset(16)]
    #[bits(128, 7)]
    pub last: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(5)]
pub struct Pad {
    #[offset(0)]
    pub c: i8,
    #[offset(4)]
    pub d: i8,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct anon_0 {
    #[offset(0)]
    #[bits(0, 12)]
    pub lo: u32,
    #[offset(1)]
    #[bits(12, 8)]
    pub mid: u32,
    #[offset(2)]
    #[bits(20, 12)]
    pub hi: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(4)]
pub struct View {
    #[offset(0)]
    #[byte_size(4)]
    #[array_len(4)]
    __bytes: Box<[u8]>,
}
impl View {
    pub fn f(this: Ptr<Self>) -> Ptr<anon_0> {
        this.reinterpret_cast()
    }
    pub fn raw_(this: Ptr<Self>) -> Ptr<u32> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Reg {
    #[offset(0)]
    #[bits(0, 4)]
    x: u32,
    #[offset(0)]
    #[bits(4, 4)]
    y: u32,
}
impl Reg {
    pub fn constructor_1(this: Ptr<Self>, mut v: u32) {
        match ({ 3_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.x = __value),
        };
        match ({ ((v) & 0xf) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.y = __value),
        };
    }
    pub fn sum(this: LvalueRef<Const<Self>>) -> u32 {
        let this = this.const_cast();
        return (((field!(this, x).read() as i32) + (field!(this, y).read() as i32)) as u32);
    }
    pub fn bump(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        {
            match ({}, &(this)) {
                (_, __tmp_0) => __tmp_0.with_mut(|__tmp_0| {
                    (*__tmp_0).x = (((*__tmp_0).x.wrapping_add(1)) & 0xf);
                }),
            }
        };
        {
            match ({ (field!(this, x).read() as i32) }, &(this)) {
                (__tmp_1, __tmp_2) => __tmp_2.with_mut(|__tmp_2| {
                    (*__tmp_2).y = (((((*__tmp_2).y as i32) + __tmp_1) as u32) & 0xf);
                }),
            }
        };
    }
    pub fn set(this: LvalueRef<Self>, mut v: u32) -> LvalueRef<Reg> {
        let this = this.as_pointer();
        {
            match ({ v }, &(this)) {
                (__tmp_3, __tmp_4) => __tmp_4.with_mut(|__tmp_4| {
                    (*__tmp_4).x = ((__tmp_3) & 0xf);
                }),
            }
        };
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Reg>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ (field!(this, x).read() as i32) } == { (field!(_a0, x).read() as i32) })
            && ({ (field!(this, y).read() as i32) } == { (field!(_a0, y).read() as i32) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise, MoveAssignable)]
#[virtual_delete]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct Base {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<Base_VTable>,
    #[offset(8)]
    #[bits(64, 3)]
    pub b: i32,
}
pub struct Base_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<Base>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub __delete: fn(Ptr<Base>),
    pub __destroy: fn(Ptr<Base>),
    pub get: fn(LvalueRef<Const<Base>>) -> i32,
}
impl Base {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Base>(c"4Base"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        __delete: |__this| {
            let __p = __this;
            __p.delete();
        },
        __destroy: |__this| {
            let __p = __this;
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| Base::get(LvalueRef::bind(__this.const_cast())),
    };
    pub fn get_virtual(this: LvalueRef<Const<Base>>) -> i32 {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().get;
        __f(this)
    }
}
impl Polymorphic for Base {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Base>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Base {
    fn delete_virtual(__p: Ptr<Base>) {
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Base {
    fn destroy_virtual(this: LvalueRef<Base>) {
        let __p = this.as_pointer();
        let __p = __p.clone();
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Base {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, b).read();
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Base>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        match ({ (((field!(_a0, b).read()) << 29) >> 29) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.b = __value),
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&Base::__VTABLE_0));
        match ({ 0_i32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.b = __value),
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[virtual_delete]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct Der {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: Base,
    #[offset(9)]
    #[bits(72, 6)]
    pub d: u32,
}
impl Der {
    const __VTABLE_0: Base_VTable = Base_VTable {
        __type: TypeInfo::of::<Der>(c"3Der"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<Der>() {
                return Some(Box::new(__p.clone()));
            }
            if __type == ::std::any::TypeId::of::<Base>() {
                return Some(Box::new(
                    (__p).map_non_null(|__p| field_ptr!(__p, __base)).clone(),
                ));
            }
            None
        },
        __delete: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            __p.delete();
        },
        __destroy: |__this| {
            let __p = (__this).derived_ptr::<Der>(offset_of_field!(Der, __base));
            Destructible::destroy(ReferenceBinding::bind_lvalue(__p))
        },
        get: |__this| {
            Der::get(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<Der>(offset_of_field!(Der, __base)),
            ))
        },
    };
    pub fn get_virtual(this: LvalueRef<Const<Der>>) -> i32 {
        Base::get_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl Upcast<Base> for Der {
    fn upcast(__p: Ptr<Der>) -> Ptr<Base> {
        (__p).map_non_null(|__p| field_ptr!(__p, __base))
    }
}
impl Downcast<Der> for Base {
    fn downcast(__p: Ptr<Base>) -> Ptr<Der> {
        (__p).map_non_null(|__p| __p.derived_ptr::<Der>(offset_of_field!(Der, __base)))
    }
}
impl Polymorphic for Der {
    fn dynamic_cast<__D: 'static>(__p: Ptr<Der>) -> Ptr<__D> {
        if __p.is_null() {
            return Ptr::null();
        }
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__cast;
        __f(__p.clone(), ::std::any::TypeId::of::<__D>())
            .map_or(Ptr::null(), |__r| *__r.downcast::<Ptr<__D>>().unwrap())
    }
}
impl Der {
    fn delete_virtual(__p: Ptr<Der>) {
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__delete;
        __f(__p);
    }
}
impl Der {
    fn destroy_virtual(this: LvalueRef<Der>) {
        let __p = this.as_pointer();
        let __p = (__p).map_non_null(|__p| field_ptr!(__p, __base));
        let __f = __p.with(|__s| __s.__vptr).get().__destroy;
        __f(__p);
    }
}
impl Der {
    pub fn get(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return (field!(field!(this, __base), b).read() + (field!(this, d).read() as i32));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Der>>) {
        let _a0 = _a0.const_cast();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        match ({ ((field!(_a0, d).read()) & 0x3f) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.d = __value),
        };
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Der>) {
        let _a0 = _a0.as_pointer();
        Base::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        match ({ (({ (*_a0.upgrade().deref()).d }) & 0x3f) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.d = __value),
        };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        Base::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&Der::__VTABLE_0));
        match ({ 0_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.d = __value),
        };
    }
}
pub fn dump_1(t: LvalueRef<Const<Flags>>) {
    let t = t.const_cast();
    let raw_: Value<Box<[u8]>> = Rc::new(RefCell::new((0..4).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_5 = { (raw_.decay()).to_any() };
        (__tmp_5).memcpy(&((t).to_any()), (4usize));
        ((__tmp_5).clone())
    };
    {
        let __begin0: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_.decay()));
        let __end0: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_.decay().offset((4_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u8 = ((*__begin0.borrow()).read());
            printf!(b"%02x", (c as i32));
        }
    }
    printf!(b" %zu\n", 4usize);
}
pub fn dump_2(t: LvalueRef<Const<Header>>) {
    let t = t.const_cast();
    let raw_: Value<Box<[u8]>> = Rc::new(RefCell::new((0..6).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_6 = { (raw_.decay()).to_any() };
        (__tmp_6).memcpy(&((t).to_any()), (6usize));
        ((__tmp_6).clone())
    };
    {
        let __begin0: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_.decay()));
        let __end0: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_.decay().offset((6_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u8 = ((*__begin0.borrow()).read());
            printf!(b"%02x", (c as i32));
        }
    }
    printf!(b" %zu\n", 6usize);
}
pub fn dump_3(t: LvalueRef<Const<Mixed>>) {
    let t = t.const_cast();
    let raw_: Value<Box<[u8]>> =
        Rc::new(RefCell::new((0..24).map(|_| 0_u8).collect::<Box<[u8]>>()));
    {
        let mut __tmp_7 = { (raw_.decay()).to_any() };
        (__tmp_7).memcpy(&((t).to_any()), (24usize));
        ((__tmp_7).clone())
    };
    {
        let __begin0: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_.decay()));
        let __end0: Value<Ptr<u8>> = Rc::new(RefCell::new(raw_.decay().offset((24_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin0.as_pointer()).bind_lvalue(),
            (__end0.as_pointer()).bind_lvalue_const(),
        ) {
            let mut c: u8 = ((*__begin0.borrow()).read());
            printf!(b"%02x", (c as i32));
        }
    }
    printf!(b" %zu\n", 24usize);
}
pub fn take_4(mut n: i32) -> i32 {
    return (n * 2);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let f: Value<Flags> = Rc::new(RefCell::new(<Flags>::default()));
    {
        match ({ true }, { f.as_pointer() }) {
            (__tmp_8, __tmp_9) => __tmp_9.with_mut(|__tmp_9| {
                (*__tmp_9).on = __tmp_8;
            }),
        }
    };
    {
        match ({ Color_BLUE }, { f.as_pointer() }) {
            (__tmp_10, __tmp_11) => __tmp_11.with_mut(|__tmp_11| {
                (*__tmp_11).color = __tmp_10;
            }),
        }
    };
    {
        match ({ Kind_C }, { f.as_pointer() }) {
            (__tmp_12, __tmp_13) => __tmp_13.with_mut(|__tmp_13| {
                (*__tmp_13).kind = __tmp_12;
            }),
        }
    };
    {
        match ({ -5_i32 }, { f.as_pointer() }) {
            (__tmp_14, __tmp_15) => __tmp_15.with_mut(|__tmp_15| {
                (*__tmp_15).s = (((__tmp_14) << 27) >> 27);
            }),
        }
    };
    {
        match ({ 300_u32 }, { f.as_pointer() }) {
            (__tmp_16, __tmp_17) => __tmp_17.with_mut(|__tmp_17| {
                (*__tmp_17).t = ((__tmp_16) & 0x1ff);
            }),
        }
    };
    ({ dump_1(LvalueRef::bind(f.as_pointer())) });
    if ({ (*f.borrow()).on })
        && (({ (*f.borrow()).color } as i32) == (Color_BLUE as i32))
        && ({ (*f.borrow()).kind } == Kind_C)
    {
        printf!(
            b"%d %d\n",
            { (*f.borrow()).s },
            ({ (*f.borrow()).t } as i32)
        );
    }
    {
        match ({}, { f.as_pointer() }) {
            (_, __tmp_18) => __tmp_18.with_mut(|__tmp_18| {
                (*__tmp_18).s = ((((*__tmp_18).s.wrapping_sub(1)) << 27) >> 27);
            }),
        }
    };
    {
        match ({ 1000 }, { f.as_pointer() }) {
            (__tmp_19, __tmp_20) => __tmp_20.with_mut(|__tmp_20| {
                (*__tmp_20).t = (((((*__tmp_20).t as i32) + __tmp_19) as u32) & 0x1ff);
            }),
        }
    };
    {
        match ({ !({ (*f.borrow()).on }) }, { f.as_pointer() }) {
            (__tmp_21, __tmp_22) => __tmp_22.with_mut(|__tmp_22| {
                (*__tmp_22).on = __tmp_21;
            }),
        }
    };
    {
        match ({ ((({ (*f.borrow()).color } as i32) - 1) as Color) }, {
            f.as_pointer()
        }) {
            (__tmp_23, __tmp_24) => __tmp_24.with_mut(|__tmp_24| {
                (*__tmp_24).color = __tmp_23;
            }),
        }
    };
    printf!(
        b"%d %d %d %d\n",
        ({ (*f.borrow()).on } as i32),
        ({ (*f.borrow()).color } as i32),
        { (*f.borrow()).s },
        ({ (*f.borrow()).t } as i32)
    );
    let h: Value<Header> = Rc::new(RefCell::new(Header {
        ihl: 5_u8,
        version: 4_u8,
        tos: 0_u8,
        len: 1500_u16,
        off: 185_u16,
        flags: 2_u16,
    }));
    ({ dump_2(LvalueRef::bind(h.as_pointer())) });
    (*h.borrow_mut()).len = ((({ (*h.borrow()).ihl } as i32) * 4) as u16);
    {
        match ({ 1 }, { h.as_pointer() }) {
            (__tmp_25, __tmp_26) => __tmp_26.with_mut(|__tmp_26| {
                (*__tmp_26).flags = (((((*__tmp_26).flags as i32) | __tmp_25) as u16) & 0x7);
            }),
        }
    };
    printf!(
        b"%d %d %d\n",
        ({ (*h.borrow()).len } as i32),
        ({ (*h.borrow()).flags } as i32),
        ({ take_4(({ (*h.borrow()).off } as i32),) })
    );
    let wire: Value<Box<[u8]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        69_u8, 1_u8, 2_u8, 3_u8, 4_u8, 5_u8, 6_u8, 7_u8,
    ])));
    {
        let mut __tmp_27 = { (h.as_pointer()).to_any() };
        (__tmp_27).memcpy(&((wire.decay()).to_any()), (6usize));
        ((__tmp_27).clone())
    };
    printf!(
        b"%d %d %d %d %d\n",
        ({ (*h.borrow()).ihl } as i32),
        ({ (*h.borrow()).version } as i32),
        ({ (*h.borrow()).len } as i32),
        ({ (*h.borrow()).off } as i32),
        ({ (*h.borrow()).flags } as i32)
    );
    let mut p: Ptr<Header> = (h.as_pointer());
    {
        match (
            {
                {
                    match ({ 9_u8 }, &(p)) {
                        (__tmp_28, __tmp_29) => __tmp_29.with_mut(|__tmp_29| {
                            (*__tmp_29).ihl = ((__tmp_28) & 0xf);
                            (*__tmp_29).ihl
                        }),
                    }
                }
            },
            &(p),
        ) {
            (__tmp_30, __tmp_31) => __tmp_31.with_mut(|__tmp_31| {
                (*__tmp_31).version = ((__tmp_30) & 0xf);
            }),
        }
    };
    printf!(
        b"%d %d %d\n",
        (field!(p, version).read() as i32),
        (field!(p, ihl).read() as i32),
        ({
            match ({}, &(p)) {
                (_, __tmp_32) => __tmp_32.with_mut(|__tmp_32| {
                    (*__tmp_32).version = (((*__tmp_32).version.wrapping_add(1)) & 0xf);
                    (*__tmp_32).version
                }),
            }
        } as i32)
    );
    let m: Value<Mixed> = Rc::new(RefCell::new(<Mixed>::default()));
    {
        let mut __tmp_33 = { (m.as_pointer()).to_any() };
        (__tmp_33).memset((0) as u8, (24usize));
        ((__tmp_33).clone())
    };
    (*m.borrow_mut()).c = 1_i8;
    {
        match ({ 5_u32 }, { m.as_pointer() }) {
            (__tmp_34, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35).a = ((__tmp_34) & 0x7);
            }),
        }
    };
    (*m.borrow_mut()).s = (-2_i32 as i16);
    {
        match ({ -(1_i64 << 38) }, { m.as_pointer() }) {
            (__tmp_36, __tmp_37) => __tmp_37.with_mut(|__tmp_37| {
                (*__tmp_37).big = (((__tmp_36) << 24) >> 24);
            }),
        }
    };
    {
        match ({ -64_i32 }, { m.as_pointer() }) {
            (__tmp_38, __tmp_39) => __tmp_39.with_mut(|__tmp_39| {
                (*__tmp_39).last = (((__tmp_38) << 25) >> 25);
            }),
        }
    };
    ({ dump_3(LvalueRef::bind(m.as_pointer())) });
    printf!(b"%lld %d\n", { (*m.borrow()).big }, { (*m.borrow()).last });
    let mut pad: Pad = Pad { c: 1_i8, d: 2_i8 };
    printf!(b"%zu %d %d\n", 5usize, (pad.c as i32), (pad.d as i32));
    let v: Value<View> = Rc::new(RefCell::new(<View>::default()));
    View::raw_(v.as_pointer()).write(305419896_u32);
    printf!(
        b"%x %x %x\n",
        (field!(View::f(v.as_pointer()), lo).read() as i32),
        (field!(View::f(v.as_pointer()), mid).read() as i32),
        (field!(View::f(v.as_pointer()), hi).read() as i32)
    );
    {
        match ({ 255_u32 }, &(View::f(v.as_pointer()))) {
            (__tmp_40, __tmp_41) => __tmp_41.with_mut(|__tmp_41| {
                (*__tmp_41).mid = ((__tmp_40) & 0xff);
            }),
        }
    };
    printf!(b"%x\n", (View::raw_(v.as_pointer()).read()));
    object!(r, Reg::constructor_1(7_u32));
    ({ Reg::bump(LvalueRef::bind(r.as_pointer())) });
    ({
        Reg::bump(LvalueRef::bind(
            ({ Reg::set(LvalueRef::bind(r.as_pointer()), 12_u32) }).as_pointer(),
        ))
    });
    let r2: Value<Reg> = Rc::new(RefCell::new((*r.borrow())));
    printf!(
        b"%u %d %zu\n",
        ({ Reg::sum(LvalueRef::bind(r.as_pointer()),) }),
        (({
            Reg::operator_eq(
                LvalueRef::bind(r.as_pointer()),
                LvalueRef::bind(r2.as_pointer()),
            )
        }) as i32),
        4usize
    );
    object!(d, Der::constructor_1());
    {
        match ({ 3 }, { field_ptr!(d.as_pointer(), __base) }) {
            (__tmp_42, __tmp_43) => __tmp_43.with_mut(|__tmp_43| {
                (*__tmp_43).b = (((__tmp_42) << 29) >> 29);
            }),
        }
    };
    {
        match ({ 60_u32 }, { d.as_pointer() }) {
            (__tmp_44, __tmp_45) => __tmp_45.with_mut(|__tmp_45| {
                (*__tmp_45).d = ((__tmp_44) & 0x3f);
            }),
        }
    };
    let b: Ptr<Base> = field_ptr!(d.as_pointer(), __base);
    printf!(
        b"%d\n",
        ({ Base::get_virtual(LvalueRef::bind((b).clone()),) })
    );
    let arr: Value<Box<[Flags]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Flags {
            on: true,
            color: Color_RED,
            kind: Kind_A,
            s: 1,
            t: 2_u32,
        },
        Flags {
            on: false,
            color: Color_GREEN,
            kind: <Kind>::default(),
            s: 0_i32,
            t: 0_u32,
        },
        <Flags>::default(),
    ])));
    let mut total: i32 = 0;
    {
        let __begin1: Value<Ptr<Flags>> = Rc::new(RefCell::new(arr.decay()));
        let __end1: Value<Ptr<Flags>> = Rc::new(RefCell::new(arr.decay().offset((3_i64) as isize)));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let x: Ptr<Flags> = (*__begin1.borrow()).clone();
            {
                match ({ 5 }, &(x)) {
                    (__tmp_46, __tmp_47) => __tmp_47.with_mut(|__tmp_47| {
                        (*__tmp_47).t = (((((*__tmp_47).t as i32) + __tmp_46) as u32) & 0x1ff);
                    }),
                }
            };
            total += ({ (field!(x, t).read() as i32) } + { field!(x, s).read() });
        }
    }
    let __decomp_5: Value<Flags> = Rc::new(RefCell::new((*arr.borrow())[(0) as usize]));
    printf!(
        b"%d %d %d %d\n",
        total,
        ({ (*__decomp_5.borrow()).on } as i32),
        { (*__decomp_5.borrow()).s },
        ({ (*__decomp_5.borrow()).t } as i32)
    );
    temporary!(__tmp_48: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
    let ref_: Ptr<i32> = temporary!(__tmp_48 = Rc::new(RefCell::new({ (*f.borrow()).s })));
    printf!(b"%d %d\n", (ref_.read()), {
        {
            match ({ 40 }, { f.as_pointer() }) {
                (__tmp_49, __tmp_50) => __tmp_50.with_mut(|__tmp_50| {
                    (*__tmp_50).s = (((__tmp_49) << 27) >> 27);
                }),
            }
        };
        { (*f.borrow()).s }
    });
    0
}
pub fn __cpp2rust_init_globals() {}
