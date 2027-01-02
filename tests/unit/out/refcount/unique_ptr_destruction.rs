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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_A_ {}
impl std_default_delete_A_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<A>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(4usize > 0_usize, "sizeof(T) > 0");;
        {
            let __p = (p).clone();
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
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_intarrarr_ {}
impl std_default_delete_intarrarr_ {
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(::std::mem::size_of::<i32>() > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<A>,
}
impl std___unique_ptr_data_A_ptr__std_default_delete_A___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<A>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_A_> =
            Rc::new(RefCell::new(<std_default_delete_A_>::default()));
        std_default_delete_A_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<A>) {
        let this = this.as_pointer();
        let mut old: Ptr<A> = field!(this, pointer_).cloned();
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            {
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            };
        }
    }
    pub fn __assign_8_struct_A_ptr_struct_std_default_delete_struct_A__1(
        this: LvalueRef<Self>,
        mut p: Ptr<A>,
        _a1: LvalueRef<std___unique_ptr_data_A_ptr__std_default_delete_A___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        {
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_intarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_intarrarr_>::default()));
        std_default_delete_intarrarr_::operator_call_3_int(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<A>) {
        std___unique_ptr_data_A_ptr__std_default_delete_A___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_A__std_default_delete_A__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_A_ptr__std_default_delete_A___true_,
}
impl std_unique_ptr_A__std_default_delete_A__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<A> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<A> {
        let this = this.as_pointer();
        let mut p: Ptr<A> = field!(field!(this, data_), pointer_).cloned();
        field!(field!(this, data_), pointer_).write(Ptr::<A>::null());
        return p;
    }
}
impl Destructible for std_unique_ptr_A__std_default_delete_A__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<A>::null());
    }
}
impl MoveAssignable for std_unique_ptr_A__std_default_delete_A__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_A__std_default_delete_A__>,
    ) -> LvalueRef<std_unique_ptr_A__std_default_delete_A__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        {
            std___unique_ptr_data_A_ptr__std_default_delete_A___true_::__assign_8_struct_A_ptr_struct_std_default_delete_struct_A__1 ( LvalueRef::bind(field_ptr!(this , data_) ) ,   { std_unique_ptr_A__std_default_delete_A__::release ( LvalueRef::bind((other ).clone()) , ) }   , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        };
        return LvalueRef::bind((this).clone());
    }
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_,
}
impl std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<i32> {
        let this = this.const_cast();
        return LvalueRef::bind(
            field!(field!(this, data_), pointer_)
                .cloned()
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_1(__return: Ptr<std_unique_ptr_A__std_default_delete_A__>) {
    std_unique_ptr_A__std_default_delete_A__::constructor_3_1(
        __return.clone(),
        Ptr::alloc(<A>::default()),
    );
    return;
}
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
        printf!(b"~A%d ", field!(this, k).read());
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
    object!(
        p,
        std_unique_ptr_A__std_default_delete_A__::constructor_3_1(Ptr::alloc(<A>::default()))
    );
    object!(q, std_unique_ptr_A__std_default_delete_A__, |q| ({
        make_unique_1(q.clone())
    }));
    field!(
        {
            std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
                q.as_pointer(),
            ))
        },
        k
    )
    .write(2);
    assign!(p = RvalueRef(q));
    printf!(
        b"%d\n",
        field!(
            {
                std_unique_ptr_A__std_default_delete_A__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            },
            k
        )
        .read()
    );
    {
        object!(
            r,
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
                Ptr::alloc_array((0..3_usize).map(|_| 0_i32).collect::<Box<[i32]>>())
            )
        );
        ({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(r.as_pointer()),
                1_usize,
            )
        })
        .as_pointer()
        .write(4);
        printf!(
            b"%d\n",
            ({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(r.as_pointer()),
                    1_usize,
                )
            })
            .as_pointer()
            .read()
        );
    }
    let mut a: Ptr<A> =
        Ptr::alloc_array((0..2_usize).map(|_| <A>::default()).collect::<Box<[A]>>());
    {
        let __p = (a).clone();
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
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
