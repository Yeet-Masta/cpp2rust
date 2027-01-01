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
pub struct std_default_delete_Point_ {}
impl std_default_delete_Point_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Point>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Point>,
}
impl std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Point>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Point>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Point_> =
            Rc::new(RefCell::new(<std_default_delete_Point_>::default()));
        std_default_delete_Point_::operator_call(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Point>) {
        std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Point__std_default_delete_Point__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_,
}
impl std_unique_ptr_Point__std_default_delete_Point__ {
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> LvalueRef<Point> {
        let this = this.const_cast();
        return LvalueRef::bind(field!(field!(this, data_), pointer_).cloned());
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Point> {
        let this = this.const_cast();
        return field!(field!(this, data_), pointer_).cloned();
    }
}
impl Destructible for std_unique_ptr_Point__std_default_delete_Point__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((field!(field!(this, data_), pointer_).cloned()).is_null()) {
            ({
                std___unique_ptr_data_Point_ptr__std_default_delete_Point___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    field!(field!(this, data_), pointer_).cloned(),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Point>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_Point__std_default_delete_Point__>,
    args: RvalueRef<Point>,
) {
    let args = args.as_pointer();
    std_unique_ptr_Point__std_default_delete_Point__::constructor_3_1(__return.clone(), {
        Ptr::alloc((*args.upgrade().deref()))
    });
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct Point {
    #[offset(0)]
    pub x: i32,
    #[offset(4)]
    pub y: i32,
}
pub fn sum_1(mut p: Point) -> i32 {
    return (p.x + p.y);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(p, (std_unique_ptr_Point__std_default_delete_Point__), |p| {
        temporary!(__tmp_0: Value<Point > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_0 = Rc::new(RefCell::new(Point { x: 3, y: 4 })));
            make_unique_0(p.clone(), RvalueRef::bind(__tmp_0.as_pointer()))
        })
    });
    {
        field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            }),
            x
        )
        .with_mut(|__v| *__v = *__v + 10)
    };
    let __rhs = (field!(
        ({
            std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                p.as_pointer(),
            ))
        }),
        x
    )
    .read()
        + field!(
            ({
                std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                    p.as_pointer(),
                ))
            }),
            y
        )
        .read());
    field!(
        ({
            std_unique_ptr_Point__std_default_delete_Point__::operator_arrow(LvalueRef::bind(
                p.as_pointer(),
            ))
        }),
        y
    )
    .write(__rhs);
    let mut s: i32 = ({
        sum_1({
            (*({
                std_unique_ptr_Point__std_default_delete_Point__::operator_deref(LvalueRef::bind(
                    p.as_pointer(),
                ))
            })
            .as_pointer()
            .upgrade()
            .deref())
        })
    });
    assert!((s == 30));
    return 0;
}
impl MoveAssignable for std_unique_ptr_Point__std_default_delete_Point__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_Point__std_default_delete_Point__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
