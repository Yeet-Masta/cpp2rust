extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn over_0(mut x: i32) {
    printf!(b"int %d\n", x);
}
pub fn over_1(mut x: f64) {
    printf!(b"double %g\n", x);
}
pub fn call_2() {
    {
        (over_0)(3)
    };
    {
        (FnPtr::<fn(i32)>::new(over_0)).call(4)
    };
    {
        (over_0)(5)
    };
}
pub fn call_ref_3() {
    {
        (FnPtr::<fn(f64)>::new(over_1)).call(1.5_f64)
    };
}
pub fn twice_4(mut x: i32) -> i32 {
    return 2 * x;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Converts {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn(i32) -> i32>,
}
impl Converts {
    pub fn to_Optionunsafefni32_i32(this: LvalueRef<Const<Self>>) -> FnPtr<fn(i32) -> i32> {
        let this = this.const_cast();
        return field!(this, f).cloned();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct ConvertsRef {}
impl ConvertsRef {
    pub fn to_Optionunsafefni32_i32(this: LvalueRef<Const<Self>>) -> FnPtr<fn(i32) -> i32> {
        let this = this.const_cast();
        return FnPtr::<fn(i32) -> i32>::new(twice_4);
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct ConvertsConst {
    #[offset(0)]
    #[byte_size(8)]
    pub f: FnPtr<fn(i32) -> i32>,
}
impl ConvertsConst {
    pub fn to_pconstOptionunsafefni32_i32(
        this: LvalueRef<Const<Self>>,
    ) -> LvalueRef<Const<FnPtr<fn(i32) -> i32>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, f));
    }
}
pub fn name_5() -> Ptr<i8> {
    return Ptr::<i8>::from_string_literal(b"other");
}
pub fn name_6() -> Ptr<i8> {
    return Ptr::<i8>::from_string_literal(b"char");
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct Friendly_int_ {
    #[offset(0)]
    secret: i32,
}
impl Friendly_int_ {
    pub fn get(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return { name_6() };
    }
    pub fn get_int(this: LvalueRef<Self>) -> Ptr<i8> {
        let this = this.as_pointer();
        return { name_5() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for Friendly_int_ {
    fn default() -> Self {
        { Friendly_int_ { secret: 9 } }
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        call_2()
    };
    {
        call_2()
    };
    {
        call_ref_3()
    };
    let c: Value<Converts> = Rc::new(RefCell::new(Converts {
        f: FnPtr::<fn(i32) -> i32>::new(twice_4),
    }));
    printf!(b"%d\n", {
        ({ Converts::to_Optionunsafefni32_i32(LvalueRef::bind(c.as_pointer())) }).call(4)
    });
    {
        temporary!(__tmp_0: Value<ConvertsRef > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(b"%d\n", {
            ({
                ConvertsRef::to_Optionunsafefni32_i32(LvalueRef::bind(temporary!(
                    __tmp_0 = Rc::new(RefCell::new(<ConvertsRef>::default()))
                )))
            })
            .call(5)
        })
    };
    let k: Value<ConvertsConst> = Rc::new(RefCell::new(ConvertsConst {
        f: FnPtr::<fn(i32) -> i32>::new(twice_4),
    }));
    printf!(b"%d\n", {
        (({ ConvertsConst::to_pconstOptionunsafefni32_i32(LvalueRef::bind(k.as_pointer())) })
            .const_cast()
            .read())
        .call(6)
    });
    let lambda: Value<FnPtr<fn(i32) -> i32>> = Rc::new(RefCell::new(FnPtr::<fn(i32) -> i32>::new(
        |mut x: i32| -> i32 {
            {
                return x + 1;
            }
        },
    )));
    printf!(b"%d\n", {
        ({ ((*lambda.borrow()).clone()).clone() }).call(1)
    });
    let f: Value<Friendly_int_> = Rc::new(RefCell::new(<Friendly_int_>::default()));
    printf!(
        b"%s %s\n",
        { Friendly_int_::get(LvalueRef::bind(f.as_pointer()),) },
        { Friendly_int_::get_int(LvalueRef::bind(f.as_pointer()),) }
    );
    0
}
pub fn __cpp2rust_init_globals() {}
