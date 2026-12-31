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
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(32)]
pub struct itimerspec {
    #[offset(0)]
    #[byte_size(16)]
    pub it_interval: libcc2rs::Timespec,
    #[offset(16)]
    #[byte_size(16)]
    pub it_value: libcc2rs::Timespec,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(VaArg, FnPtrArg, Trivial, ByteRepr, Clone, ZeroInitialization)]
#[byte_size(8)]
pub struct sigval {
    #[offset(0)]
    #[byte_size(8)]
    #[array_len(8)]
    __bytes: Box<[u8]>,
}
impl sigval {
    pub fn sival_int(this: Ptr<Self>) -> Ptr<i32> {
        this.reinterpret_cast()
    }
    pub fn sival_ptr(this: Ptr<Self>) -> Ptr<AnyPtr> {
        this.reinterpret_cast()
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_default_delete_int_ {}
impl std_default_delete_int_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<i32>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((::std::mem::size_of::<i32>() > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<i32>,
}
impl std___unique_ptr_data_int_ptr__std_default_delete_int___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<i32>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<i32>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_> =
            Rc::new(RefCell::new(<std_default_delete_int_>::default()));
        std_default_delete_int_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<i32>) {
        std___unique_ptr_data_int_ptr__std_default_delete_int___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int__std_default_delete_int__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptr__std_default_delete_int___true_,
}
impl std_unique_ptr_int__std_default_delete_int__ {
    pub fn get(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
}
impl Destructible for std_unique_ptr_int__std_default_delete_int__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptr__std_default_delete_int___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<i32>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_int__std_default_delete_int__>,
    args: RvalueRef<i32>,
) {
    let args = args.as_pointer();
    std_unique_ptr_int__std_default_delete_int__::constructor_3_1(
        __return.clone(),
        Ptr::alloc((args.read())),
    );
    return;
}
pub fn identity_1(mut x: i32) -> i32 {
    return x;
}
pub fn swap_by_ptr_2(mut a: Ptr<i32>, mut b: Ptr<i32>) {
    let mut tmp: i32 = (a.read());
    a.write((b.read()));
    b.write(tmp);
}
pub fn swap_by_ref_3(a: LvalueRef<i32>, b: LvalueRef<i32>) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    let mut tmp: i32 = (a.read());
    a.write((b.read()));
    b.write(tmp);
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let mut x: i32 = 0;
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((x)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let mut a: i32 = 1;
    let mut b: i32 = ({ identity_1(a) });
    {
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((b)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let c: Value<i32> = Rc::new(RefCell::new(2));
    let mut p: Ptr<i32> = (c.as_pointer());
    {
        {
            let mut __tmp_0 = { (p.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_0)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    let d: Value<i32> = Rc::new(RefCell::new(3));
    let e: Value<i32> = Rc::new(RefCell::new(4));
    ({ swap_by_ptr_2((d.as_pointer()), (e.as_pointer())) });
    let f: Value<i32> = Rc::new(RefCell::new(4));
    let g: Value<i32> = Rc::new(RefCell::new(5));
    ({
        swap_by_ref_3(
            LvalueRef::bind(f.as_pointer()),
            LvalueRef::bind(g.as_pointer()),
        )
    });
    let mut h: Ptr<i32> = Ptr::alloc(6);
    {
        {
            let mut __tmp_1 = { (h.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_1)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    h.delete();
    let mut i: Ptr<i32> = Ptr::alloc_array(Box::<[_]>::from([7, 8, 0_i32]));
    {
        {
            {
                {
                    let mut __tmp_2 = { (elem!(i, 0).read()) };
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_2)));
                };
                {
                    libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((' ' as i8)));
                }
            };
            {
                let mut __tmp_3 = { (elem!(i, 1).read()) };
                libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_3)));
            }
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    i.delete();
    ({ swap_by_ptr_2(Ptr::alloc(7), Ptr::alloc(8)) });
    ({
        swap_by_ptr_2(
            Ptr::alloc(7).offset((0) as isize),
            Ptr::alloc(8).offset((0) as isize),
        )
    });
    ({
        swap_by_ref_3(
            LvalueRef::bind(Ptr::alloc(9)),
            LvalueRef::bind(Ptr::alloc(10)),
        )
    });
    ({
        swap_by_ref_3(
            LvalueRef::bind((Ptr::alloc(9)).offset((0) as isize)),
            LvalueRef::bind((Ptr::alloc(10)).offset((0) as isize)),
        )
    });
    object!(
        j,
        std_unique_ptr_int__std_default_delete_int__::constructor_3_1(Ptr::alloc(11))
    );
    let mut k: Ptr<i32> =
        ({ std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(j.as_pointer())) });
    {
        {
            let mut __tmp_4 = { (k.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_4)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    object!(l, (std_unique_ptr_int__std_default_delete_int__), |l| {
        temporary!(__tmp_5: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        ({
            temporary!(__tmp_5 = Rc::new(RefCell::new(11)));
            make_unique_0(l.clone(), RvalueRef::bind(__tmp_5.as_pointer()))
        })
    });
    let mut m: Ptr<i32> =
        ({ std_unique_ptr_int__std_default_delete_int__::get(LvalueRef::bind(l.as_pointer())) });
    {
        {
            let mut __tmp_6 = { (m.read()) };
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put((__tmp_6)));
        };
        {
            libcc2rs::cout().with_mut(|__v: &mut Stream| __v.put(('\n' as i8)));
        }
    };
    assert!(({ ((*c.borrow()) == 2) }));
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_int__std_default_delete_int__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!("std_unique_ptr_int__std_default_delete_int__::move_assign is never defined")
    }
}
pub fn __cpp2rust_init_globals() {}
