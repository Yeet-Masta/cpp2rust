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
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(4)]
pub struct SetB_int_ {
    #[offset(0)]
    pub s: i32,
}
impl SetB_int_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<SetB_int_>>) {
        let o = o.const_cast();
        field!(this, s).write(field!(o, s).read());
    }
    pub fn constructor_3(this: Ptr<Self>, o: RvalueRef<SetB_int_>) {
        let o = o.as_pointer();
        field!(this, s).write(field!(o, s).read());
        field!(o, s).write(0_i32);
    }
}
impl CopyAssignable for SetB_int_ {
    fn copy_assign(this: LvalueRef<Self>, o: LvalueRef<Const<SetB_int_>>) -> LvalueRef<SetB_int_> {
        let this = this.as_pointer();
        let o = o.const_cast();
        field!(this, s).write(field!(o, s).read());
        return LvalueRef::bind((this).clone());
    }
}
impl MoveAssignable for SetB_int_ {
    fn move_assign(this: LvalueRef<Self>, o: RvalueRef<SetB_int_>) -> LvalueRef<SetB_int_> {
        let this = this.as_pointer();
        let o = o.as_pointer();
        swap(
            (field_ptr!(this, s)).bind_lvalue(),
            (field_ptr!(o, s)).bind_lvalue(),
        );
        return LvalueRef::bind((this).clone());
    }
}
impl Default for SetB_int_ {
    fn default() -> Self {
        { SetB_int_ { s: 0_i32 } }
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(4)]
pub struct Set {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: SetB_int_,
}
impl Set {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Set>) {
        let _a0 = _a0.as_pointer();
        SetB_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(_a0, __base)),
        );
    }
    pub fn constructor_3(this: Ptr<Self>, o: LvalueRef<Const<Set>>) {
        let o = o.const_cast();
        SetB_int_::constructor_2(
            field_ptr!(this, __base),
            LvalueRef::bind(field_ptr!(o, __base)),
        );
    }
    pub fn constructor_4(this: Ptr<Self>, o: RvalueRef<Set>) {
        let o = o.as_pointer();
        SetB_int_::constructor_3(
            field_ptr!(this, __base),
            RvalueRef::bind(field_ptr!(o, __base)),
        );
    }
}
impl Default for Set {
    fn default() -> Self {
        {
            Set {
                __base: <SetB_int_>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Gl {
    #[offset(0)]
    pub n: u16,
    #[offset(2)]
    #[byte_size(2)]
    #[array_len(1)]
    pub a: Box<[u16]>,
}
impl Gl {
    pub fn second(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return if (field!(this, n).read() as i32) > 1 {
            (array_elem!(this, a, 1).read()) as i32
        } else {
            -1_i32
        };
    }
    pub fn at1(this: LvalueRef<Const<Self>>) -> Ptr<u16> {
        let this = this.const_cast();
        return array_field_ptr!(this, a).offset((1) as isize);
    }
    pub fn nth(this: LvalueRef<Const<Self>>, mut i: i32) -> i32 {
        let this = this.const_cast();
        return (array_elem!(this, a, i).read()) as i32;
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let a: Value<Set> = Rc::new(RefCell::new(<Set>::default()));
    (*a.borrow_mut()).__base.s = 4;
    object!(b, Set::constructor_2(LvalueRef::bind(a.as_pointer())));
    object!(c, Set::constructor_2(LvalueRef::bind(a.as_pointer())));
    object!(d, Set::constructor_3(LvalueRef::bind(c.as_pointer())));
    object!(e, Set::constructor_4(RvalueRef::bind(a.as_pointer())));
    printf!(
        b"%d %d %d %d %d\n",
        { (*a.borrow()).__base.s },
        { (*b.borrow()).__base.s },
        { (*c.borrow()).__base.s },
        { (*d.borrow()).__base.s },
        { (*e.borrow()).__base.s }
    );
    assign!(d = c);
    assign!(d = RvalueRef(b));
    printf!(b"%d %d\n", { (*d.borrow()).__base.s }, {
        (*b.borrow()).__base.s
    });
    let buf: Value<Box<[u16]>> = Rc::new(RefCell::new(Box::<[_]>::from([2_u16, 7_u16, 9_u16])));
    let mut g: Ptr<Gl> = buf.decay().reinterpret_cast::<Gl>();
    printf!(
        b"%d %d %d\n",
        { Gl::second(LvalueRef::bind((g).clone()),) },
        (({ Gl::at1(LvalueRef::bind((g).clone()),) }).read()) as i32,
        { Gl::nth(LvalueRef::bind((g).clone()), 1,) }
    );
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
