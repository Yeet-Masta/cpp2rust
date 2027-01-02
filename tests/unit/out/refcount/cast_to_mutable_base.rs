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
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct B_int_ {
    #[offset(0)]
    pub v: i32,
}
impl B_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<B_int_>>) {
        let o = o.const_cast();
        field!(this, v).write(field!(o, v).read() + 1);
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<B_int_>) {
        let o = o.as_pointer();
        this.write(<B_int_>::default());
        swap(
            (field_ptr!(this, v)).bind_lvalue(),
            (field_ptr!(o, v)).bind_lvalue(),
        );
    }
}
impl Default for B_int_ {
    fn default() -> Self {
        { B_int_ { v: 1 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct D {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: B_int_,
}
impl D {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<D>>) {
        let o = o.const_cast();
        B_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(o, __base)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<D>) {
        let o = o.as_pointer();
        B_int_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(o, __base)),
        );
    }
}
impl Default for D {
    fn default() -> Self {
        {
            D {
                __base: <B_int_>::default(),
            }
        }
    }
}
pub fn get_1(b: LvalueRef<B_int_>) -> i32 {
    let b = b.as_pointer();
    return field!(b, v).read();
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let d: Value<D> = Rc::new(RefCell::new(<D>::default()));
    (*d.borrow_mut()).__base.v = 5;
    object!(c, D::constructor_2(LvalueRef::bind(d.as_pointer())));
    object!(e, D::constructor_3(RvalueRef::bind(d.as_pointer())));
    printf!(
        b"%d %d %d\n",
        { (*c.borrow()).__base.v },
        { (*e.borrow()).__base.v },
        { (*d.borrow()).__base.v }
    );
    printf!(b"%d\n", {
        get_1(LvalueRef::bind(field_ptr!(c.as_pointer(), __base)))
    });
    ((*e.borrow_mut()).__base).v = 3;
    printf!(b"%d\n", { (*e.borrow()).__base.v });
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
pub fn __cpp2rust_init_globals() {
    let _ = in_place_index_0.with(|_| ());
}
