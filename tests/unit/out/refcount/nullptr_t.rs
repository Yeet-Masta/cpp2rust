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
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct S {
    #[offset(0)]
    pub v: i32,
}
impl S {
    pub fn constructor_1(this: Ptr<Self>, mut _a0: AnyPtr) {
        field!(this, v).write(1);
    }
    pub fn constructor_2(this: Ptr<Self>, mut _a0: Ptr<i32>) {
        field!(this, v).write(2);
    }
}
pub fn f_0(mut _a0: AnyPtr) -> i32 {
    return 1;
}
pub fn f_1(mut p: Ptr<i32>) -> i32 {
    return if !(p).is_null() { 3 } else { 2 };
}
pub fn impl_2(_a0: TrueType) -> i32 {
    let _a0: Value<TrueType> = Rc::new(RefCell::new(_a0));
    return 1;
}
pub fn impl_3(_a0: FalseType) -> i32 {
    let _a0: Value<FalseType> = Rc::new(RefCell::new(_a0));
    return 0;
}
pub fn g_4(mut _a0: i32) -> i32 {
    return (({ impl_2(TrueType) }) * 10) + ({ impl_3(FalseType) });
}
pub fn g_5(mut _a0: f64) -> i32 {
    return (({ impl_3(FalseType) }) * 10) + ({ impl_3(FalseType) });
}
pub fn g_6(mut _a0: Ptr<i32>) -> i32 {
    return (({ impl_3(FalseType) }) * 10) + ({ impl_2(TrueType) });
}
pub fn is_null_7(mut p: Ptr<i32>) -> bool {
    return (p).is_null();
}
pub fn is_null_8(p: AnyPtr) -> bool {
    let p: Value<AnyPtr> = Rc::new(RefCell::new(p));
    return true;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<AnyPtr> = Rc::new(RefCell::new(Ptr::<()>::null().to_any()));
    let m: Value<AnyPtr> = Rc::new(RefCell::new(Ptr::<()>::null().to_any()));
    let mut p: Ptr<i32> = Ptr::<i32>::null();
    let mut c: Ptr<i8> = Ptr::<i8>::null();
    let x: Value<i32> = Rc::new(RefCell::new(0));
    printf!(
        b"%d %d %d %d\n",
        { f_0(Ptr::<()>::null().to_any(),) },
        { f_1((p).clone(),) },
        { f_1(x.as_pointer(),) },
        { f_0(AnyPtr::default(),) }
    );
    printf!(
        b"%d %d %d\n",
        ({ (p).clone() } == { Ptr::<i32>::null() }) as i32,
        ((c).is_null()) as i32,
        (AnyPtr::default() == AnyPtr::default()) as i32
    );
    {
        temporary!(__tmp_0: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_1: Value<S > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            field!(
                temporary!(
                    __tmp_0,
                    S::constructor_1(__tmp_0.as_pointer(), Ptr::<()>::null().to_any())
                ),
                v
            )
            .read(),
            field!(
                temporary!(__tmp_1, S::constructor_2(__tmp_1.as_pointer(), (p).clone())),
                v
            )
            .read()
        )
    };
    printf!(b"%d %d %d\n", { g_4(1,) }, { g_5(1.5_f64,) }, {
        g_6(x.as_pointer())
    });
    printf!(
        b"%d %d\n",
        ({ is_null_7((p).clone(),) }) as i32,
        ({ is_null_8(Ptr::<()>::null().to_any(),) }) as i32
    );
    let five: Value<Tag<()>> = Rc::new(RefCell::new(Tag::new()));
    let t: Value<TrueType> = Rc::new(RefCell::new(TrueType));
    let u: Value<TrueType> = Rc::new(RefCell::new(*t.borrow()));
    printf!(
        b"%d %d %d %d\n",
        ({ integral_constant_operator_Call_9(LvalueRef::bind(five.as_pointer()),) }) as i32,
        5 as i32,
        (({ integral_constant_operator_Call_10(LvalueRef::bind(t.as_pointer()),) }) as bool) as i32,
        ((({ integral_constant_convert_11(LvalueRef::bind(u.as_pointer()),) }) as bool) as bool)
            as i32
    );
    printf!(b"%d\n", (8usize == 8usize) as i32);
    0
}
pub fn integral_constant_operator_Call_9(_a0: LvalueRef<Const<Tag<()>>>) -> i32 {
    let _a0 = _a0.const_cast();
    return 5;
}
pub fn integral_constant_operator_Call_10(_a0: LvalueRef<Const<TrueType>>) -> bool {
    let _a0 = _a0.const_cast();
    return true;
}
pub fn integral_constant_convert_11(_a0: LvalueRef<Const<TrueType>>) -> bool {
    let _a0 = _a0.const_cast();
    return true;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_integral_int_ {}
libcc2rs::foreign_struct!(std_is_integral_int_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_pointer_int_ {}
libcc2rs::foreign_struct!(std_is_pointer_int_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_integral_double_ {}
libcc2rs::foreign_struct!(std_is_integral_double_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_pointer_double_ {}
libcc2rs::foreign_struct!(std_is_pointer_double_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_integral_int_ptr_ {}
libcc2rs::foreign_struct!(std_is_integral_int_ptr_);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_is_pointer_int_ptr_ {}
libcc2rs::foreign_struct!(std_is_pointer_int_ptr_);
pub fn __cpp2rust_init_globals() {}
