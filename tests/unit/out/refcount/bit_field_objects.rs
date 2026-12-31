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
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_Agg_ {}
impl std_default_delete_Agg_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Agg>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((72usize > 0_usize), "sizeof(T) > 0");;
        {
            let __p = p;
            if !__p.is_null() {
                Destructible::destroy(ReferenceBinding::bind_lvalue(__p.clone()));
                __p.delete();
            }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Agg>,
}
impl std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Agg>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Agg>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Agg_> =
            Rc::new(RefCell::new(<std_default_delete_Agg_>::default()));
        std_default_delete_Agg_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Agg>) {
        std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_three_way_comparable]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Agg__std_default_delete_Agg__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_,
}
impl std_unique_ptr_Agg__std_default_delete_Agg__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Agg> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_Agg__std_default_delete_Agg__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Agg_ptr__std_default_delete_Agg___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Agg>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_Agg__std_default_delete_Agg__>,
    args: LvalueRef<Agg>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Agg__std_default_delete_Agg__::constructor_3_1(__return.clone(), {
        Ptr::alloc((*args.upgrade().deref()).clone())
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct Item {
    #[offset(0)]
    #[byte_size(32)]
    pub name: Vec<i8>,
    #[offset(32)]
    #[bits(256, 10)]
    pub id: u32,
    #[offset(33)]
    #[bits(266, 1)]
    pub live: bool,
    #[offset(33)]
    #[bits(267, 4)]
    pub prio: i32,
    #[offset(40)]
    #[byte_size(32)]
    pub note: Vec<i8>,
}
impl Item {
    pub fn constructor_1(this: Ptr<Self>, n: ParameterObject<Vec<i8>>, mut p: i32) {
        let n = n.as_pointer();
        field!(this, name).write(n.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        match ({ 700_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.id = __value),
        };
        match ({ true }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.live = __value),
        };
        match ({ (((p) << 28) >> 28) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.prio = __value),
        };
        field!(this, note).write({
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"n")).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_2(this: Ptr<Self>) {
        field!(this, name).write(vec![0]);
        match ({ 700_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.id = __value),
        };
        match ({ true }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.live = __value),
        };
        match ({ -1_i32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.prio = __value),
        };
        field!(this, note).write(vec![0]);
    }
    pub fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<Item>) {
        let _a0 = _a0.as_pointer();
        field!(this, name).write(field!(_a0, name).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        match ({ (({ (*_a0.upgrade().deref()).id }) & 0x3ff) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.id = __value),
        };
        match ({ { (*_a0.upgrade().deref()).live } }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.live = __value),
        };
        match (
            { ((({ (*_a0.upgrade().deref()).prio }) << 28) >> 28) },
            &(this),
        ) {
            (__value, __object) => __object.with_mut(|__s| __s.prio = __value),
        };
        field!(this, note).write(field!(_a0, note).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(72)]
pub struct Agg {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
    #[offset(32)]
    #[bits(256, 3)]
    pub a: u32,
    #[offset(32)]
    #[bits(259, 13)]
    pub b: u32,
    #[offset(40)]
    #[byte_size(32)]
    pub t: Vec<i8>,
}
impl Agg {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Agg>) {
        let _a0 = _a0.as_pointer();
        field!(this, s).write(field!(_a0, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        match ({ (({ (*_a0.upgrade().deref()).a }) & 0x7) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.a = __value),
        };
        match ({ (({ (*_a0.upgrade().deref()).b }) & 0x1fff) }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.b = __value),
        };
        field!(this, t).write(field!(_a0, t).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, s).write(vec![0]);
        match ({ 0_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.a = __value),
        };
        match ({ 0_u32 }, &(this)) {
            (__value, __object) => __object.with_mut(|__s| __s.b = __value),
        };
        field!(this, t).write(vec![0]);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Outer_In {
    #[offset(0)]
    #[bits(0, 4)]
    pub p: u32,
    #[offset(0)]
    #[bits(4, 12)]
    pub q: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Outer {
    #[offset(0)]
    pub k: i32,
    #[offset(4)]
    #[byte_size(8)]
    #[array_len(2)]
    pub in_: Box<[Outer_In]>,
    #[offset(16)]
    #[byte_size(8)]
    pub next: Ptr<Outer_In>,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Only {
    #[offset(0)]
    pub x: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Lead {
    #[offset(0)]
    #[bits(4, 4)]
    pub v: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Wide {
    #[offset(0)]
    #[bits(0, 64)]
    pub a: u64,
    #[offset(8)]
    #[bits(64, 33)]
    pub b: u64,
    #[offset(12)]
    #[bits(97, 31)]
    pub c: u64,
    #[offset(16)]
    #[bits(128, 1)]
    pub z: bool,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct T_5_ {
    #[offset(0)]
    #[bits(0, 5)]
    pub lo: u32,
    #[offset(0)]
    #[bits(5, 27)]
    pub hi: u32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[is_three_way_comparable]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Cmp {
    #[offset(0)]
    #[bits(0, 2)]
    pub a: u32,
    #[offset(0)]
    #[bits(2, 6)]
    pub b: i32,
}
impl Cmp {
    pub fn operator_cmp(
        this: LvalueRef<Const<Self>>,
        _a0: LvalueRef<Const<Cmp>>,
    ) -> libcc2rs::StrongOrdering {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        {
            let cmp: Value<libcc2rs::StrongOrdering> = Rc::new(RefCell::new(
                libcc2rs::StrongOrdering::from(std::cmp::Ord::cmp(
                    &(this.with(|__s| __s.a) as i32),
                    &(_a0.with(|__s| __s.a) as i32),
                )),
            ));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow());
            }
        }
        {
            let cmp: Value<libcc2rs::StrongOrdering> =
                Rc::new(RefCell::new(libcc2rs::StrongOrdering::from(
                    std::cmp::Ord::cmp(&(this.with(|__s| __s.b)), &(_a0.with(|__s| __s.b))),
                )));
            if !(libcc2rs::is_eq(({ (*cmp.borrow()) }))) {
                return (*cmp.borrow());
            }
        }
        return (*libcc2rs::strong_ordering_equal().upgrade().deref());
    }
    pub fn operator_eq(this: LvalueRef<Const<Self>>, _a0: LvalueRef<Const<Cmp>>) -> bool {
        let this = this.const_cast();
        let _a0 = _a0.const_cast();
        return ({ (this.with(|__s| __s.a) as i32) } == { (_a0.with(|__s| __s.a) as i32) })
            && ({ this.with(|__s| __s.b) } == { _a0.with(|__s| __s.b) });
    }
}
libcc2rs::shared_static!(
    pub static side_1: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn pick_2(i: LvalueRef<Item>) -> LvalueRef<Item> {
    let i = i.as_pointer();
    (*side_1.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind((i).clone());
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(i, (Item), |i| {
        temporary!(__tmp_0: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Item::constructor_1(
            i.clone(),
            ParameterObject::bind(temporary!(
                __tmp_0 = Rc::new(RefCell::new({
                    let mut __bytes = (Ptr::<i8>::from_string_literal(b"x")).to_c_bytes();
                    __bytes.push(0);
                    __bytes
                }))
            )),
            -3_i32,
        )
    });
    object!(j, Item::constructor_2());
    printf!(
        b"%s %u %d %d %s %d\n",
        (field_ref!(i.as_pointer(), name).decay()),
        ({ (*i.borrow()).id } as i32),
        ({ (*i.borrow()).live } as i32),
        { (*i.borrow()).prio },
        (field_ref!(i.as_pointer(), note).decay()),
        { (*j.borrow()).prio }
    );
    {
        match ({ 400 }, {
            ({ pick_2(LvalueRef::bind(i.as_pointer())) }).as_pointer()
        }) {
            (__tmp_1, __tmp_2) => __tmp_2.with_mut(|__tmp_2| {
                (*__tmp_2).id = (((((*__tmp_2).id as i32) + __tmp_1) as u32) & 0x3ff);
            }),
        }
    };
    {
        match (
            {
                (((({ pick_2(LvalueRef::bind(i.as_pointer())) })
                    .as_pointer()
                    .with(|__s| __s.id) as i32)
                    + 1) as u32)
            },
            { ({ pick_2(LvalueRef::bind(i.as_pointer())) }).as_pointer() },
        ) {
            (__tmp_3, __tmp_4) => __tmp_4.with_mut(|__tmp_4| {
                (*__tmp_4).id = ((__tmp_3) & 0x3ff);
            }),
        }
    };
    {
        match ({ (side_1.with(|rc| *rc.borrow()) > 5) }, {
            ({ pick_2(LvalueRef::bind(i.as_pointer())) }).as_pointer()
        }) {
            (__tmp_5, __tmp_6) => __tmp_6.with_mut(|__tmp_6| {
                (*__tmp_6).live = __tmp_5;
            }),
        }
    };
    printf!(
        b"%u %d %d\n",
        ({ (*i.borrow()).id } as i32),
        ({ (*i.borrow()).live } as i32),
        side_1.with(|rc| *rc.borrow())
    );
    let a: Value<Agg> = Rc::new(RefCell::new(Agg {
        s: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"s")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
        a: ((9 & 7) as u32),
        b: 5000_u32,
        t: {
            let mut __bytes = (Ptr::<i8>::from_string_literal(b"t")).to_c_bytes();
            __bytes.push(0);
            __bytes
        },
    }));
    let _dtor_a = DestroyGuard::new(&a);
    let c: Value<Agg> = Rc::new(RefCell::new((*a.borrow()).clone()));
    let _dtor_c = DestroyGuard::new(&c);
    {
        match ({}, { c.as_pointer() }) {
            (_, __tmp_7) => __tmp_7.with_mut(|__tmp_7| {
                (*__tmp_7).b = (((*__tmp_7).b.wrapping_add(1)) & 0x1fff);
            }),
        }
    };
    object!(p, (std_unique_ptr_Agg__std_default_delete_Agg__), |p| ({
        make_unique_0(p.clone(), LvalueRef::bind(c.as_pointer()))
    }));
    {
        match ({ 7 }, {
            ({
                std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            })
        }) {
            (__tmp_8, __tmp_9) => __tmp_9.with_mut(|__tmp_9| {
                (*__tmp_9).a = (((((*__tmp_9).a as i32) ^ __tmp_8) as u32) & 0x7);
            }),
        }
    };
    printf!(
        b"%u %u %s %u %u\n",
        ({ (*a.borrow()).a } as i32),
        ({ (*a.borrow()).b } as i32),
        (field_ref!(
            ({
                std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            }),
            t
        )
        .decay()),
        (({
            std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
                p.as_pointer(),
            ))
        })
        .with(|__s| __s.a) as i32),
        (({
            std_unique_ptr_Agg__std_default_delete_Agg__::operator_arrow(LvalueRef::bind(
                p.as_pointer(),
            ))
        })
        .with(|__s| __s.b) as i32)
    );
    let o: Value<Outer> = Rc::new(RefCell::new(Outer {
        k: 1,
        in_: Box::<[_]>::from([
            Outer_In { p: 2_u32, q: 3_u32 },
            Outer_In { p: 4_u32, q: 5_u32 },
        ]),
        next: Ptr::<Outer_In>::null(),
    }));
    (*o.borrow_mut()).next = (array_field_ptr!(o.as_pointer(), in_).offset((1) as isize));
    {
        match ({ 700 }, { { (*o.borrow()).next.clone() } }) {
            (__tmp_10, __tmp_11) => __tmp_11.with_mut(|__tmp_11| {
                (*__tmp_11).q = (((((*__tmp_11).q as i32) * __tmp_10) as u32) & 0xfff);
            }),
        }
    };
    {
        match (
            {
                ({
                    match ({}, { { (*o.borrow()).next.clone() } }) {
                        (_, __tmp_12) => __tmp_12.with_mut(|__tmp_12| {
                            let __old = (*__tmp_12).p;
                            (*__tmp_12).p = (((*__tmp_12).p.wrapping_sub(1)) & 0xf);
                            __old
                        }),
                    }
                })
                .wrapping_add(20_u32)
            },
            { array_field_ptr!(o.as_pointer(), in_).offset((0) as isize) },
        ) {
            (__tmp_13, __tmp_14) => __tmp_14.with_mut(|__tmp_14| {
                (*__tmp_14).p = ((__tmp_13) & 0xf);
            }),
        }
    };
    printf!(
        b"%d %d %d %zu\n",
        (array_elem!(o.as_pointer(), in_, 0).with(|__s| __s.p) as i32),
        (array_elem!(o.as_pointer(), in_, 1).with(|__s| __s.q) as i32),
        (array_elem!(o.as_pointer(), in_, 1).with(|__s| __s.p) as i32),
        24usize
    );
    printf!(b"%zu %zu %zu %zu\n", 8usize, 4usize, 24usize, 4usize);
    let mut w: Wide = Wide {
        a: !0_u64,
        b: (1_u64 << 32),
        c: 77_u64,
        z: true,
    };
    w.a >>= 1;
    {
        match ({ 5_u64 }, &mut (w.b)) {
            (__tmp_15, __tmp_16) => {
                (*__tmp_16) = (((*__tmp_16) | __tmp_15) & 0x1ffffffff);
            }
        }
    };
    {
        match ({ 78 }, &mut (w.c)) {
            (__tmp_17, __tmp_18) => {
                (*__tmp_18) = (((((*__tmp_18) as i32) - __tmp_17) as u64) & 0x7fffffff);
            }
        }
    };
    printf!(b"%llx %llx %llx %d\n", w.a, w.b, w.c, (w.z as i32));
    let t: Value<T_5_> = Rc::new(RefCell::new(<T_5_>::default()));
    {
        match ({ 33_u32 }, { t.as_pointer() }) {
            (__tmp_19, __tmp_20) => __tmp_20.with_mut(|__tmp_20| {
                (*__tmp_20).lo = ((__tmp_19) & 0x1f);
            }),
        }
    };
    {
        match ({ !0_u32 }, { t.as_pointer() }) {
            (__tmp_21, __tmp_22) => __tmp_22.with_mut(|__tmp_22| {
                (*__tmp_22).hi = ((__tmp_21) & 0x7ffffff);
            }),
        }
    };
    printf!(
        b"%u %u\n",
        ({ (*t.borrow()).lo } as i32),
        ({ (*t.borrow()).hi } as i32)
    );
    let x: Value<Cmp> = Rc::new(RefCell::new(Cmp {
        a: 1_u32,
        b: -4_i32,
    }));
    let y: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 1_u32, b: 3 }));
    printf!(
        b"%d %d\n",
        (libcc2rs::is_lt(
            ({
                Cmp::operator_cmp(
                    LvalueRef::bind(x.as_pointer()),
                    LvalueRef::bind(y.as_pointer()),
                )
            })
        ) as i32),
        (({
            Cmp::operator_eq(
                LvalueRef::bind(x.as_pointer()),
                LvalueRef::bind(y.as_pointer()),
            )
        }) as i32)
    );
    object!(mut v, (CxxVector<Item>), |v| CxxVector::construct((v), ()));
    CxxVector::emplace_back(
        (&mut v),
        (
            Ptr::<i8>::from_string_literal(b"a"),
            <RvalueRef<i32>>::bind((Rc::new(RefCell::new(1))).as_pointer()),
        ),
    );
    CxxVector::push_back((&mut v), (j.as_pointer()).bind_lvalue_const());
    {
        let __begin1: Value<RandomAccessIterator<Item>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<Item>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let e: Ptr<Item> =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer();
            {
                match ({ 2 }, &(e)) {
                    (__tmp_23, __tmp_24) => __tmp_24.with_mut(|__tmp_24| {
                        (*__tmp_24).id = (((((*__tmp_24).id as i32) / __tmp_23) as u32) & 0x3ff);
                    }),
                }
            };
        }
    }
    printf!(
        b"%u %d\n",
        ((v).element((1_usize)).with(|__s| __s.id) as i32),
        (v).element((0_usize)).with(|__s| __s.prio)
    );
    let f: Value<FnPtr<fn() -> u32>> = Rc::new(RefCell::new(lambda!(
        {
            let t: Value<T_5_> = Rc::new(RefCell::new((*t.borrow())));
        },
        || -> u32 {
            {
                match ({}, { t.as_pointer() }) {
                    (_, __tmp_25) => __tmp_25.with_mut(|__tmp_25| {
                        (*__tmp_25).lo = (((*__tmp_25).lo.wrapping_add(1)) & 0x1f);
                    }),
                }
            };
            return { (*t.borrow()).lo };
        }
    )));
    ({ (*f.borrow()).call() });
    printf!(b"%u\n", ({ (*f.borrow()).call() }));
    let mut n: i32 = (if w.z {
        { (*t.borrow()).lo }
    } else {
        { (*t.borrow()).hi }
    } as i32);
    let mut b: bool = (!(w.z)) || ({ (*t.borrow()).lo } != 0);
    &({
        {
            match ({ 7_u32 }, { t.as_pointer() }) {
                (__tmp_26, __tmp_27) => __tmp_27.with_mut(|__tmp_27| {
                    (*__tmp_27).lo = ((__tmp_26) & 0x1f);
                }),
            }
        };
        {
            match ({ 1_u32 }, { t.as_pointer() }) {
                (__tmp_28, __tmp_29) => __tmp_29.with_mut(|__tmp_29| {
                    (*__tmp_29).hi = ((__tmp_28) & 0x7ffffff);
                }),
            }
        }
    });
    printf!(
        b"%d %d %u\n",
        n,
        (b as i32),
        (({ (*t.borrow()).lo } as i32) + ({ (*t.borrow()).hi } as i32))
    );
    let __decomp_3: Ptr<Agg> = a.as_pointer();
    {
        match ({ 2_u32 }, &(__decomp_3)) {
            (__tmp_30, __tmp_31) => __tmp_31.with_mut(|__tmp_31| {
                (*__tmp_31).a = ((__tmp_30) & 0x7);
            }),
        }
    };
    {
        match ({ 1 }, &(__decomp_3)) {
            (__tmp_32, __tmp_33) => __tmp_33.with_mut(|__tmp_33| {
                (*__tmp_33).b = (((((*__tmp_33).b as i32) + __tmp_32) as u32) & 0x1fff);
            }),
        }
    };
    printf!(
        b"%u %u\n",
        ({ (*a.borrow()).a } as i32),
        ({ (*a.borrow()).b } as i32)
    );
    let _ = sw_4.with(|_| ());
    {
        match ({ ({ k_5.with(|rc| *rc.borrow()).b } as u64) }, {
            sw_4.with(|v| v.as_pointer())
        }) {
            (__tmp_34, __tmp_35) => __tmp_35.with_mut(|__tmp_35| {
                (*__tmp_35).b = ((__tmp_34) & 0x1ffffffff);
            }),
        }
    };
    printf!(b"%d\n", ({ sw_4.with(|rc| *rc.borrow()).b } as i32));
    0
}
libcc2rs::shared_static!(
    static sw_4: Value<Wide> = Rc::new(RefCell::new(<Wide>::default()));
);
libcc2rs::shared_static!(
    static k_5: Value<Cmp> = Rc::new(RefCell::new(Cmp { a: 3_u32, b: 4 }));
);
pub struct OrphanRuleMarker;
impl Cpp17EmplaceConstructible<CxxAllocator<Self>, (Ptr<i8>, RvalueRef<i32>), OrphanRuleMarker>
    for Item
{
    fn emplace_construct(
        a: LvalueRef<CxxAllocator<Self>>,
        p: Ptr<Self>,
        __args: (Ptr<i8>, RvalueRef<i32>),
    ) {
        let (args_2, args_3) = __args;
        let a = a.as_pointer();
        let args_3 = args_3.as_pointer();
        &({
            let __p = ((p).to_any()).reinterpret_cast::<Self>();
            {
                temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                Item::constructor_1(
                    __p.clone(),
                    ParameterObject::bind(temporary!(
                        __tmp_36 = Rc::new(RefCell::new({
                            let mut __bytes = (args_2).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    )),
                    (args_3.read()),
                )
            };
            __p
        });
    }
}
impl Constructor<(RvalueRef<Self>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        Item::constructor_5(__return.clone(), RvalueRef::bind((args).clone()));
    }
}
impl Constructor<(LvalueRef<Const<Self>>,)> for Item {
    fn construct(__return: Ptr<Self>, __args: (LvalueRef<Const<Self>>,)) {
        let (args,) = __args;
        let args = args.const_cast();
        __return.write({ (*args.upgrade().deref()).clone() });
    }
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_Agg__std_default_delete_Agg__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Agg__std_default_delete_Agg__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = side_1.with(|_| ());
}
