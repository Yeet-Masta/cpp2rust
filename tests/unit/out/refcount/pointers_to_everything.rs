extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
thread_local!(
    pub static count_0: Value<i32> = Rc::new(RefCell::new(0_i32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(16)]
pub struct foo {
    #[offset(8)]
    pub x: i32,
}
impl foo {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x).write(0_i32);
        field!(this, x).write({ (*count_0.with(Value::clone).borrow_mut()).postfix_inc() });
    }
}
impl Destructible for foo {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        printf!(b"%d ", field!(this, x).read());
        (*count_0.with(Value::clone).borrow_mut()).prefix_dec();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct B {
    #[offset(0)]
    #[byte_size(8)]
    pub __vptr: VPtr<B_VTable>,
    #[offset(8)]
    pub k: i32,
}
pub struct B_VTable {
    pub __type: TypeInfo,
    pub __cast: fn(Ptr<B>, ::std::any::TypeId) -> Option<Box<dyn ::std::any::Any>>,
    pub print: fn(LvalueRef<Const<B>>),
}
impl B {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<B>(c"1B"),
        __cast: |__this, __type| {
            let __p = __this;
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            None
        },
        print: |__this| B::print(LvalueRef::bind(__this.const_cast())),
    };
    pub fn print_virtual(this: LvalueRef<Const<B>>) {
        let __f = this.const_cast().with(|__s| __s.__vptr).get().print;
        __f(this)
    }
}
impl B {
    pub fn print(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        printf!(b"B%d\n", field!(this, k).read());
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, k).write(3);
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<B>>) {
        let _a0 = _a0.const_cast();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, k).write(field!(_a0, k).read());
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<B>) {
        let _a0 = _a0.as_pointer();
        field!(this, __vptr).write(VPtr::new(&B::__VTABLE_0));
        field!(this, k).write({ (*_a0.upgrade().deref()).k });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(16)]
pub struct D {
    #[offset(0)]
    #[byte_size(16)]
    pub __base: B,
}
impl D {
    const __VTABLE_0: B_VTable = B_VTable {
        __type: TypeInfo::of::<D>(c"1D"),
        __cast: |__this, __type| {
            let __p = (__this).derived_ptr::<D>(offset_of_field!(D, __base));
            if __type == ::std::any::TypeId::of::<()>() {
                return Some(Box::new(__p.to_any().clone()));
            }
            if __type == ::std::any::TypeId::of::<D>() {
                return Some(Box::new(__p.clone()));
            }
            None
        },
        print: |__this| {
            D::print(LvalueRef::bind(
                (__this.const_cast()).derived_ptr::<D>(offset_of_field!(D, __base)),
            ))
        },
    };
    pub fn print_virtual(this: LvalueRef<Const<D>>) {
        B::print_virtual(LvalueRef::bind(
            (this.const_cast()).map_non_null(|__p| field_ptr!(__p, __base)),
        ))
    }
}
impl D {
    pub fn print(this: LvalueRef<Const<Self>>) {
        let this = this.const_cast();
        printf!(b"D\n");
    }
    pub fn same(this: LvalueRef<Const<Self>>, __return: Ptr<B>) {
        let this = this.const_cast();
        let s: Ptr<B> = __return.clone();
        B::constructor_2(__return.clone(), LvalueRef::bind(field_ptr!(this, __base)));
        return;
    }
    pub fn constructor_1(this: Ptr<Self>) {
        B::constructor_1(field_ptr!(this, __base));
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<D>>) {
        let _a0 = _a0.const_cast();
        B::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<D>) {
        let _a0 = _a0.as_pointer();
        B::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(_a0, __base)),
        );
        field!(field!(this, __base), __vptr).write(VPtr::new(&D::__VTABLE_0));
    }
}
impl D {
    pub fn compute(this: LvalueRef<Const<Self>>, __return: Ptr<B>) {
        let this = this.const_cast();
        let sub: Ptr<B> = __return.clone();
        B::constructor_2(
            __return.clone(),
            LvalueRef::bind((field_ptr!(this, __base)).reinterpret_cast::<B>()),
        );
        return;
    }
}
thread_local!(
    pub static cp_1: Value<Ptr<i8>> = Rc::new(RefCell::new(
        Ptr::<i8>::from_string_literal(b"abc").reinterpret_cast::<i8>(),
    ));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Base {
    #[offset(0)]
    pub b: i32,
}
impl Base {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Base {
    fn default() -> Self {
        { Base { b: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct Mid {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Base,
    #[offset(4)]
    pub m: i32,
}
impl Mid {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Mid {
    fn default() -> Self {
        {
            Mid {
                __base: <Base>::default(),
                m: 2,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(12)]
pub struct Der {
    #[offset(0)]
    #[byte_size(8)]
    pub __base: Mid,
    #[offset(8)]
    pub d: i32,
}
impl Der {
    pub fn paint(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return field!(this, d).read();
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Der {
    fn default() -> Self {
        {
            Der {
                __base: <Mid>::default(),
                d: 3,
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(24)]
pub struct Ent {
    #[offset(0)]
    pub id: i32,
    #[offset(8)]
    #[byte_size(16)]
    pub p: MemberFunctionPointer<FnPtr<fn(LvalueRef<Base>) -> i32>>,
}
thread_local!(
    pub static ents_2: Value<Box<[Ent]>> = Rc::new(RefCell::new(Box::<[_]>::from([
        Ent {
            id: 1,
            p: ((MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Der>) -> i32>::new(Der::paint)))
                .with_object(
                    |__this: LvalueRef<Mid>| {
                        LvalueRef::bind(
                            (__this.as_pointer()).derived_ptr::<Der>(offset_of_field!(Der, __base)),
                        )
                    },
                    -((offset_of_field!(Der, __base)) as isize),
                ))
            .with_object(
                |__this: LvalueRef<Base>| {
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<Mid>(offset_of_field!(Mid, __base)),
                    )
                },
                -((offset_of_field!(Mid, __base)) as isize),
            ),
        },
        Ent {
            id: 2,
            p: MemberFunctionPointer::null(),
        },
        Ent {
            id: 3,
            p: ((MemberFunctionPointer::new(FnPtr::<fn(LvalueRef<Der>) -> i32>::new(Der::paint)))
                .with_object(
                    |__this: LvalueRef<Mid>| {
                        LvalueRef::bind(
                            (__this.as_pointer()).derived_ptr::<Der>(offset_of_field!(Der, __base)),
                        )
                    },
                    -((offset_of_field!(Der, __base)) as isize),
                ))
            .with_object(
                |__this: LvalueRef<Base>| {
                    LvalueRef::bind(
                        (__this.as_pointer()).derived_ptr::<Mid>(offset_of_field!(Mid, __base)),
                    )
                },
                -((offset_of_field!(Mid, __base)) as isize),
            ),
        },
    ])));
);
pub fn f_3() -> i32 {
    return *(*n_4.with(Value::clone).borrow_mut()).prefix_inc();
}
thread_local!(
    static n_4: Value<i32> = Rc::new(RefCell::new(0_i32));
);
thread_local!(
    pub static rf_5: FnPtr<fn() -> i32> = FnPtr::<fn() -> i32>::new(f_3);
);
pub fn bar_6(mut i: i32) -> i32 {
    return i;
}
thread_local!(
    pub static gp_7: Value<AnyPtr> = Rc::new(RefCell::new(AnyPtr::default()));
);
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        let a: Value<Box<[Box<[foo]>]>> = Rc::new(RefCell::new(
            (0..2)
                .map(|_| (0..2).map(|_| ZeroInitialization::zero_init()).collect())
                .collect(),
        ));
        for __tmp_0 in 0..2 {
            for __tmp_1 in 0..2 {
                foo::constructor_1(
                    a.as_pointer()
                        .decay()
                        .offset(__tmp_0)
                        .decay()
                        .offset(__tmp_1),
                );
            }
        }
        let _dtor_a = DestroyGuard::new(&a);
    }
    printf!(b"%d\n", count_0.with(|rc| *rc.borrow()));
    object!(d, D::constructor_1());
    {
        temporary!(__tmp_2: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            B::print_virtual(LvalueRef::bind(temporary!(__tmp_2, {
                D::compute(LvalueRef::bind(d.as_pointer()), __tmp_2.as_pointer())
            })))
        }
    };
    {
        temporary!(__tmp_3: Value<B > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            B::print_virtual(LvalueRef::bind(temporary!(__tmp_3, {
                D::same(LvalueRef::bind(d.as_pointer()), __tmp_3.as_pointer())
            })))
        }
    };
    let mut cpp0: Ptr<Ptr<i8>> = Ptr::alloc((*cp_1.with(Value::clone).borrow()).clone());
    Ptr::alloc((*cp_1.with(Value::clone).borrow()).clone());
    {
        let mut __bytes = (cpp0.read()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let r: Value<Der> = Rc::new(RefCell::new(<Der>::default()));
    printf!(
        b"%d %d %d\n",
        {
            ({ ((*ents_2.with(Value::clone).borrow())[(0) as usize].p).clone() }).call(
                LvalueRef::bind(field_ptr!(field_ptr!(r.as_pointer(), __base), __base)),
            )
        },
        {
            ((*ents_2.with(Value::clone).borrow())[(1) as usize].p == MemberFunctionPointer::null())
                as i32
        },
        {
            ({ ((*ents_2.with(Value::clone).borrow())[(2) as usize].p).clone() }).call(
                LvalueRef::bind(field_ptr!(field_ptr!(r.as_pointer(), __base), __base)),
            )
        }
    );
    printf!(
        b"%d %d %d\n",
        { bar_6({ rf_5.with(FnPtr::clone).call() },) },
        { rf_5.with(FnPtr::clone).call() },
        { bar_6({ rf_5.with(FnPtr::clone).call() },) }
    );
    let mut np: MemberFunctionPointer<FnPtr<fn(LvalueRef<Der>) -> i32>> =
        MemberFunctionPointer::null();
    let mut b: bool = !(np).is_null();
    printf!(b"%d %d\n", b as i32, !(false) as i32);
    gp_7.with(|rc| *rc.borrow_mut() = (r.as_pointer()).to_any());
    let mut q: AnyPtr = (*gp_7.with(Value::clone).borrow()).clone();
    printf!(
        b"%d\n",
        ({ (q).clone() } == { (*gp_7.with(Value::clone).borrow()).clone() }) as i32
    );
    0
}
pub fn __cpp2rust_init_globals() {
    let _ = count_0.with(|_| ());
    let _ = cp_1.with(|_| ());
    let _ = ents_2.with(|_| ());
    let _ = rf_5.with(|_| ());
    let _ = gp_7.with(|_| ());
}
