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
pub struct std_default_delete_intarrarr_ {}
impl std_default_delete_intarrarr_ {
    pub fn operator_call_3_int(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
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
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_intarrarr___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_intarrarr__std_default_delete_intarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_intarrarr__std_default_delete_intarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array((0..size).map(|_| 0_i32).collect::<Box<[i32]>>()),
    );
    return;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(
        g,
        (std_unique_ptr_intarrarr__std_default_delete_intarrarr__),
        |g| ({ make_unique_0(g.clone(), 2_usize,) })
    );
    ({
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(g.as_pointer()),
            0_usize,
        )
    })
    .as_pointer()
    .write(11);
    ({
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
            LvalueRef::bind(g.as_pointer()),
            1_usize,
        )
    })
    .as_pointer()
    .write(12);
    let mut g_ptr: Ptr<i32> = ({
        std_unique_ptr_intarrarr__std_default_delete_intarrarr__::get(LvalueRef::bind(
            g.as_pointer(),
        ))
    });
    elem!(g_ptr, 0).write(13);
    elem!(g_ptr, 1).write(14);
    assert!(
        (((({
            std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                LvalueRef::bind(g.as_pointer()),
                0_usize,
            )
        })
        .as_pointer()
        .read())
            + (({
                std_unique_ptr_intarrarr__std_default_delete_intarrarr__::operator_index(
                    LvalueRef::bind(g.as_pointer()),
                    1_usize,
                )
            })
            .as_pointer()
            .read()))
            == 27)
    );
    return 0;
}
impl MoveAssignable for std_unique_ptr_intarrarr__std_default_delete_intarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_intarrarr__std_default_delete_intarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
