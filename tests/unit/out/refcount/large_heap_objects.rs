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
pub struct std_default_delete_Seg_ {}
impl std_default_delete_Seg_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Seg>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!(3145736usize > 0_usize, "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Seg>,
}
impl std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Seg>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Seg>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Seg_> =
            Rc::new(RefCell::new(<std_default_delete_Seg_>::default()));
        std_default_delete_Seg_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_Seg__std_default_delete_Seg__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Seg>) {
        std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Seg__std_default_delete_Seg__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_,
}
impl std_unique_ptr_Seg__std_default_delete_Seg__ {
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Seg> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Seg__std_default_delete_Seg__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            {
                std___unique_ptr_data_Seg_ptr__std_default_delete_Seg___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            };
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Seg>::null());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(3145736)]
pub struct Seg {
    #[offset(0)]
    #[byte_size(2097152)]
    #[array_len(262144)]
    pub t: Box<[i64]>,
    #[offset(2097152)]
    #[byte_size(1048576)]
    #[array_len(262144)]
    pub lazy: Box<[i32]>,
    #[offset(3145728)]
    pub n: i32,
}
impl Seg {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, t).write((0..262144).map(|_| 0_i64).collect::<Box<[i64]>>());
        field!(this, lazy).write((0..262144).map(|_| 0_i32).collect::<Box<[i32]>>());
        field!(this, n).write(5);
        array_elem!(this, t, 7).write(3_i64);
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        u,
        std_unique_ptr_Seg__std_default_delete_Seg__::constructor_3_1({
            let __p = Ptr::alloc(<Seg as ZeroInitialization>::zero_init());
            Seg::constructor_1(__p.clone());
            __p
        })
    );
    object!(
        w,
        std_unique_ptr_Seg__std_default_delete_Seg__::constructor_3_1({
            let __p = Ptr::alloc(<Seg as ZeroInitialization>::zero_init());
            Seg::constructor_1(__p.clone());
            __p
        })
    );
    printf!(
        b"%d\n",
        field!(
            {
                std_unique_ptr_Seg__std_default_delete_Seg__::operator_arrow(LvalueRef::bind(
                    u.as_pointer(),
                ))
            },
            n
        )
        .read()
    );
    let mut p: Ptr<P_0> = Ptr::alloc(<P_0>::default());
    let mut q: Ptr<P_0> = Ptr::alloc(<P_0>::default());
    let mut r: Ptr<P_0> = Ptr::alloc_array(
        (0..2_usize)
            .map(|_| <P_0>::default())
            .collect::<Box<[P_0]>>(),
    );
    array_elem!(r.offset((1) as isize), a, 3).write(2);
    printf!(
        b"%d\n",
        { array_elem!(q, a, 5).read() } + { array_elem!(r.offset((1) as isize), a, 3).read() }
    );
    p.delete();
    q.delete();
    r.delete();
    let mut b: Ptr<i32> =
        Ptr::alloc_array((0..5000000_usize).map(|_| 0_i32).collect::<Box<[i32]>>());
    printf!(b"%d\n", elem!(b, 9).read());
    b.delete();
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8000000)]
pub struct P_0 {
    #[offset(0)]
    #[byte_size(8000000)]
    #[array_len(2000000)]
    pub a: Box<[i32]>,
}
impl MoveAssignable for std_unique_ptr_Seg__std_default_delete_Seg__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_Seg__std_default_delete_Seg__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
