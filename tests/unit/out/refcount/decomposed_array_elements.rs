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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<i32>,
        _a1: LvalueRef<std___unique_ptr_data_int_ptr__std_default_delete_int___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_int__std_default_delete_int__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_4_1(
            field_ptr!(this, data_),
            {
                std_unique_ptr_int__std_default_delete_int__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            },
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut p: Ptr<i32> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(args.read()),
    );
    return;
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible)]
#[byte_size(32)]
pub struct T {
    #[offset(0)]
    #[byte_size(32)]
    pub s: Vec<i8>,
}
impl T {
    pub fn constructor_1(this: Ptr<Self>, mut c: Ptr<i8>) {
        field!(this, s).write({
            let mut __bytes = (c).to_c_bytes();
            __bytes.push(0);
            __bytes
        });
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<T>>) {
        let o = o.const_cast();
        field!(this, s).write({
            let mut r = field!(o, s).cloned();
            r.pop();
            (Ptr::<i8>::from_string_literal(b"\'")).with_c_str(|__s| r.extend_from_slice(__s));
            r.push(0);
            r
        });
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<T>) {
        let o = o.as_pointer();
        field!(this, s).write(field!(o, s).with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        {
            let __s = (Ptr::<i8>::from_string_literal(b"m")).to_c_bytes();
            field!(this, s).with_mut(|__v: &mut Vec<i8>| __v.append_chars(&__s));
        };
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(144)]
pub struct G {
    #[offset(0)]
    #[byte_size(128)]
    #[array_len(2, 2)]
    pub t: Box<[Box<[T]>]>,
    #[offset(128)]
    #[byte_size(16)]
    #[array_len(2)]
    pub u: Box<[std_unique_ptr_int__std_default_delete_int__]>,
}
impl G {
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<G>) {
        let _a0 = _a0.as_pointer();
        for __tmp_0 in 0..2 {
            for __tmp_1 in 0..2 {
                T::constructor_3(
                    field_ptr!(this, t)
                        .decay()
                        .offset(__tmp_0)
                        .decay()
                        .offset(__tmp_1),
                    RvalueRef::bind(
                        array_field_ptr!(_a0, t)
                            .offset(__tmp_0)
                            .decay()
                            .offset(__tmp_1),
                    ),
                );
            }
        }
        for __tmp_2 in 0..2 {
            std_unique_ptr_int__std_default_delete_int__::constructor_6(
                field_ptr!(this, u).decay().offset(__tmp_2),
                RvalueRef::bind(array_field_ptr!(_a0, u).offset(__tmp_2)),
            );
        }
    }
    pub fn constructor_1(this: Ptr<Self>) {
        {
            {
                T::constructor_1(
                    field_ptr!(this, t).decay().offset(0).decay().offset(0),
                    Ptr::<i8>::from_string_literal(b"a"),
                );
                T::constructor_1(
                    field_ptr!(this, t).decay().offset(0).decay().offset(1),
                    Ptr::<i8>::from_string_literal(b"b"),
                );
            };
            {
                T::constructor_1(
                    field_ptr!(this, t).decay().offset(1).decay().offset(0),
                    Ptr::<i8>::from_string_literal(b"c"),
                );
                T::constructor_1(
                    field_ptr!(this, t).decay().offset(1).decay().offset(1),
                    Ptr::<i8>::from_string_literal(b"d"),
                );
            };
        };
        {
            temporary!(__tmp_3: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_4: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                {
                    temporary!(__tmp_3 = Rc::new(RefCell::new(1)));
                    make_unique_0(
                        field_ptr!(this, u).decay().offset(0),
                        RvalueRef::bind(__tmp_3.as_pointer()),
                    )
                };
                {
                    temporary!(__tmp_4 = Rc::new(RefCell::new(2)));
                    make_unique_0(
                        field_ptr!(this, u).decay().offset(1),
                        RvalueRef::bind(__tmp_4.as_pointer()),
                    )
                };
            }
        };
    }
}
thread_local!(
    pub static calls_2: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn g_3() -> LvalueRef<G> {
    let _ = x_4.with(|_| ());
    (*calls_2.with(Value::clone).borrow_mut()).prefix_inc();
    return LvalueRef::bind(x_4.with(|v| v.as_pointer()));
}
thread_local!(
    static x_4: Value<G> = {
        let __static: Value<G> = {
            let __v: Value<G> = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            G::constructor_1(__v.as_pointer());
            __v
        };
        libcc2rs::register_static_destructor(|| {
            Destructible::destroy(ReferenceBinding::bind_lvalue(
                x_4.with(Value::clone).as_pointer(),
            ))
        });
        __static
    };
);
pub fn mk_5(__return: Ptr<G>) {
    (*calls_2.with(Value::clone).borrow_mut()).prefix_inc();
    G::constructor_1(__return.clone());
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let __decomp_6: Value<Box<[Box<[T]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
            .collect(),
    ));
    {
        let __tmp_5 = array_field_ptr!(({ g_3() }).as_pointer(), t);
        for __tmp_6 in 0..2 {
            for __tmp_7 in 0..2 {
                T::constructor_2(
                    __decomp_6
                        .as_pointer()
                        .decay()
                        .offset(__tmp_6)
                        .decay()
                        .offset(__tmp_7),
                    LvalueRef::bind(__tmp_5.offset((__tmp_6) as isize).decay().offset(__tmp_7)),
                );
            }
        }
    };
    let _dtor___decomp_6 = DestroyGuard::new(&__decomp_6);
    printf!(
        b"%s%s%s%s %d\n",
        field_ref!(__decomp_6.decay().offset(0).decay().offset(0), s).decay(),
        field_ref!(__decomp_6.decay().offset(0).decay().offset(1), s).decay(),
        field_ref!(__decomp_6.decay().offset(1).decay().offset(0), s).decay(),
        field_ref!(__decomp_6.decay().offset(1).decay().offset(1), s).decay(),
        calls_2.with(|rc| *rc.borrow())
    );
    let __decomp_7: Value<Box<[std_unique_ptr_int__std_default_delete_int__]>> = Rc::new(
        RefCell::new((0..2).map(|_| ZeroInitialization::zero_init()).collect()),
    );
    {
        temporary!(__tmp_10: Value<G > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __tmp_8 = match temporary!(__tmp_10, { mk_5(__tmp_10.as_pointer(),) }) {
                __tmp_9 => array_field_ptr!(__tmp_9, u),
            };
            for __tmp_11 in 0..2 {
                std_unique_ptr_int__std_default_delete_int__::constructor_6(
                    __decomp_7.as_pointer().decay().offset(__tmp_11),
                    RvalueRef::bind(__tmp_8.offset((__tmp_11) as isize)),
                );
            }
        }
    };
    let _dtor___decomp_7 = DestroyGuard::new(&__decomp_7);
    printf!(
        b"%d %d %d\n",
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                __decomp_7.decay().offset(0),
            ))
        })
        .as_pointer()
        .read(),
        ({
            std_unique_ptr_int__std_default_delete_int__::operator_deref(LvalueRef::bind(
                __decomp_7.decay().offset(1),
            ))
        })
        .as_pointer()
        .read(),
        calls_2.with(|rc| *rc.borrow())
    );
    let __decomp_8: Value<Box<[Box<[T]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
            .collect(),
    ));
    {
        let __tmp_12 = array_field_ptr!(({ g_3() }).as_pointer(), t);
        for __tmp_13 in 0..2 {
            for __tmp_14 in 0..2 {
                T::constructor_3(
                    __decomp_8
                        .as_pointer()
                        .decay()
                        .offset(__tmp_13)
                        .decay()
                        .offset(__tmp_14),
                    RvalueRef::bind(
                        __tmp_12
                            .offset((__tmp_13) as isize)
                            .decay()
                            .offset(__tmp_14),
                    ),
                );
            }
        }
    };
    let _dtor___decomp_8 = DestroyGuard::new(&__decomp_8);
    printf!(
        b"%s%s%s%s %d\n",
        field_ref!(__decomp_8.decay().offset(0).decay().offset(0), s).decay(),
        field_ref!(__decomp_8.decay().offset(0).decay().offset(1), s).decay(),
        field_ref!(__decomp_8.decay().offset(1).decay().offset(0), s).decay(),
        field_ref!(__decomp_8.decay().offset(1).decay().offset(1), s).decay(),
        calls_2.with(|rc| *rc.borrow())
    );
    object!(mut v, CxxVector<G>, |v| CxxVector::construct(v, (2_usize,)));
    let mut i: i32 = 0;
    let __decomp_9: Value<Box<[Box<[T]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
            .collect(),
    ));
    {
        let __tmp_15 = array_field_ptr!((v).element(i.postfix_inc() as usize), t);
        for __tmp_16 in 0..2 {
            for __tmp_17 in 0..2 {
                T::constructor_2(
                    __decomp_9
                        .as_pointer()
                        .decay()
                        .offset(__tmp_16)
                        .decay()
                        .offset(__tmp_17),
                    LvalueRef::bind(
                        __tmp_15
                            .offset((__tmp_16) as isize)
                            .decay()
                            .offset(__tmp_17),
                    ),
                );
            }
        }
    };
    let _dtor___decomp_9 = DestroyGuard::new(&__decomp_9);
    printf!(
        b"%s %s %d\n",
        field_ref!(__decomp_9.decay().offset(0).decay().offset(1), s).decay(),
        field_ref!(__decomp_9.decay().offset(1).decay().offset(0), s).decay(),
        i
    );
    let __decomp_10: Value<Box<[Box<[T]>]>> = Rc::new(RefCell::new(
        (0..2)
            .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
            .collect(),
    ));
    {
        temporary!(__tmp_20: Value<G > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __tmp_18 = match temporary!(__tmp_20, { mk_5(__tmp_20.as_pointer(),) }) {
                __tmp_19 => array_field_ptr!(__tmp_19, t),
            };
            for __tmp_21 in 0..2 {
                for __tmp_22 in 0..2 {
                    T::constructor_3(
                        __decomp_10
                            .as_pointer()
                            .decay()
                            .offset(__tmp_21)
                            .decay()
                            .offset(__tmp_22),
                        RvalueRef::bind(
                            __tmp_18
                                .offset((__tmp_21) as isize)
                                .decay()
                                .offset(__tmp_22),
                        ),
                    );
                }
            }
        }
    };
    let _dtor___decomp_10 = DestroyGuard::new(&__decomp_10);
    printf!(
        b"%s %s %d\n",
        field_ref!(__decomp_10.decay().offset(0).decay().offset(1), s).decay(),
        field_ref!(__decomp_10.decay().offset(1).decay().offset(0), s).decay(),
        calls_2.with(|rc| *rc.borrow())
    );
    0
}
pub fn allocator_allocate_11(
    self_: LvalueRef<CxxAllocator<G>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<G> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<G> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_12(_a0: LvalueRef<Const<CxxAllocator<G>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(144usize as u64)
        as usize;
}
pub fn allocator_construct_13(_a0: LvalueRef<CxxAllocator<G>>, mut object: Ptr<G>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<G>();
        G::constructor_1(__p.clone());
        __p
    };
}
pub fn allocator_destroy_14(_a0: LvalueRef<CxxAllocator<G>>, mut object: Ptr<G>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
impl Constructor<()> for G {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        G::constructor_1(__return.clone());
    }
}
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = calls_2.with(|_| ());
}
