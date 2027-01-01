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
pub struct Thing {
    #[offset(0)]
    pub x: i32,
}
impl Thing {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn used(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, x).read();
    }
}
impl Default for Thing {
    fn default() -> Self {
        { Thing { x: 1 } }
    }
}
pub fn unused_2(t: LvalueRef<Thing>) -> i32 {
    let t = t.as_pointer();
    object!(u, Thing::constructor_2(1, 2));
    Thing::operator_call(LvalueRef::bind((t).clone()), 3);
    {
        release_3(Ptr::<Opaque>::null())
    };
    return {
        ({
            ({
                ({
                    {
                        missing_4(absent_0.with(|rc| *rc.borrow()), {
                            let __idx0 = (1) as usize;
                            names_1.with(|rc| rc.borrow()[__idx0].clone())
                        })
                    }
                } + { { Thing::lost(LvalueRef::bind((t).clone()), 2) } })
            } + { { ({ Thing::make() }).x } })
        } + { { Thing::gone_5_int(LvalueRef::bind((t).clone()), 1) } })
    } + { { never_5(4) } };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Box_int_ {
    #[offset(0)]
    pub t: i32,
}
impl Box_int_ {
    pub fn go(this: LvalueRef<Self>) -> i32 {
        let this = this.as_pointer();
        return { Box_int_::hidden(LvalueRef::bind(this.clone()), field!(this, t).read()) };
    }
}
pub fn also_6(b: LvalueRef<Box_int_>) -> i32 {
    let b = b.as_pointer();
    return { Box_int_::go(LvalueRef::bind((b).clone())) };
}
pub fn main() {
    let size: usize = ::std::env::args().map(|arg| arg.len() + 1).sum();
    let args: Value<Box<[i8]>> = Rc::new(RefCell::new(vec![0; size].into_boxed_slice()));
    let args_ptr: Ptr<i8> = args.decay();
    let mut off = 0;
    let argv: Value<Box<[Ptr<i8>]>> = Rc::new(RefCell::new(
        ::std::env::args()
            .map(|arg| {
                let ptr = args_ptr.offset(off);
                ptr.write_c_bytes(arg.as_bytes());
                off += arg.len() + 1;
                ptr
            })
            .chain(::std::iter::once(Ptr::null()))
            .collect(),
    ));
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0(::std::env::args().len() as i32, argv.decay()));
}
fn main_0(argc: i32, _a1: Ptr<Ptr<i8>>) -> i32 {
    let t: Value<Thing> = Rc::new(RefCell::new(<Thing>::default()));
    if argc > 50 {
        let mut b: Box_int_ = Box_int_ { t: 1 };
    }
    printf!(b"%d\n", { Thing::used(LvalueRef::bind(t.as_pointer()),) });
    0
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Full {
    #[offset(0)]
    pub v: i32,
}
impl Full {}
impl Destructible for Full {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
}
#[derive(TypeTraits)]
#[is_copy_constructible]
#[derive(CppRecord, Destructible, TriviallyDestructible, Memberwise, MoveAssignable)]
#[memberwise(copy_assign)]
#[byte_size(4)]
pub struct Deep {
    #[offset(0)]
    #[byte_size(4)]
    pub __base: Thing,
}
impl Deep {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, o: LvalueRef<Const<Deep>>) {
        let o = o.const_cast();
        field!(this, __base).write(field!(o, __base).read());
    }
}
impl Default for Deep {
    fn default() -> Self {
        {
            Deep {
                __base: <Thing>::default(),
            }
        }
    }
}
pub fn third_9() -> i32 {
    return { (*full_7.with(Value::clone).borrow()).v } + {
        (*fulls_8.with(Value::clone).borrow())[(1) as usize].v
    };
}
pub fn fourth_10() -> i32 {
    let d: Value<Deep> = Rc::new(RefCell::new(<Deep>::default()));
    (*d.borrow_mut()).__base.x = 7;
    object!(e, Deep::constructor_2(LvalueRef::bind(d.as_pointer())));
    return { { (*e.borrow()).__base }.x };
}
thread_local!(
    pub static fn_11: Value<FnPtr<fn(i32, Ptr<i8>) -> i32>> =
        Rc::new(RefCell::new(FnPtr::<fn(i32, Ptr<i8>) -> i32>::new(
            missing_4,
        )));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct Holder_refmissing_ {}
pub fn held_12() -> FnPtr<fn(i32, Ptr<i8>) -> i32> {
    return (*fn_11.with(Value::clone).borrow()).clone();
}
impl Box_int_ {
    pub fn hidden(this: LvalueRef<Self>, mut _a0: i32) -> i32 {
        unreachable!("Box<int>::hidden is never defined")
    }
}
impl Thing {
    pub fn constructor_2(this: Ptr<Self>, mut _a0: i32, mut _a1: i32) {
        unreachable!("Thing::Thing is never defined")
    }
}
impl Thing {
    pub fn gone_5_int(this: LvalueRef<Self>, mut t: i32) -> i32 {
        unreachable!("Thing::gone is never defined")
    }
}
impl Thing {
    pub fn lost(this: LvalueRef<Const<Self>>, mut k: i32) -> i32 {
        unreachable!("Thing::lost is never defined")
    }
}
impl Thing {
    pub fn make() -> Thing {
        unreachable!("Thing::make is never defined")
    }
}
impl Thing {
    pub fn operator_call(this: LvalueRef<Self>, mut _a0: i32) {
        unreachable!("Thing::operator() is never defined")
    }
}
thread_local!(
    pub static absent_0: Value<i32> = <Value<i32> as ZeroInitialization>::zero_init();
);

thread_local!(
    pub static full_7: Value<Full> = <Value<Full> as ZeroInitialization>::zero_init();
);

thread_local!(
    pub static fulls_8: Value<Box<[Full]>> =
        <Value<Box<[Full]>> as ZeroInitialization>::zero_init();
);

pub fn missing_4(mut a: i32, mut b: Ptr<i8>) -> i32 {
    unreachable!("missing is never defined")
}
thread_local!(
    pub static names_1: Value<Box<[Ptr<i8>]>> =
        <Value<Box<[Ptr<i8>]>> as ZeroInitialization>::zero_init();
);

pub fn never_5(mut t: i32) -> i32 {
    unreachable!("never is never defined")
}
pub fn release_3(mut o: Ptr<Opaque>) {
    unreachable!("release is never defined")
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
pub struct Opaque;
pub fn __cpp2rust_init_globals() {
    let _ = fn_11.with(|_| ());
}
