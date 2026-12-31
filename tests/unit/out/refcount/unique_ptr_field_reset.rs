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
pub struct std_default_delete_Data_ {}
impl std_default_delete_Data_ {
    pub fn operator_call(this: LvalueRef<Const<Self>>, mut p: Ptr<Data>) {
        let this = this.const_cast();
        const _: () = assert!(true, "!is_void<T>::value");;
        const _: () = assert!((4usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
impl std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    pub fn constructor_4_1(
        this: Ptr<Self>,
        mut p: Ptr<Data>,
        _a1: LvalueRef<std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_>,
        _a2: TrueType,
    ) {
        let _a1 = _a1.as_pointer();
        let _a2: Value<TrueType> = Rc::new(RefCell::new(_a2));
        field!(this, pointer_).write((p).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Data>,
}
impl std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Data>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_Data_> =
            Rc::new(RefCell::new(<std_default_delete_Data_>::default()));
        std_default_delete_Data_::operator_call(LvalueRef::bind(deleter.as_pointer()), (p).clone());
    }
    pub fn __reset(this: LvalueRef<Self>, mut p: Ptr<Data>) {
        let this = this.as_pointer();
        let mut old: Ptr<Data> = this.with(|__s| __s.pointer_.clone());
        field!(this, pointer_).write((p).clone());
        if !((old).is_null()) {
            ({
                std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__destroy(
                    LvalueRef::bind(this.clone()),
                    (old).clone(),
                )
            });
        }
    }
    pub fn __assign_8_struct_Data_ptr_struct_std_default_delete_struct_Data__1(
        this: LvalueRef<Self>,
        mut p: Ptr<Data>,
        _a1: LvalueRef<std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_>,
    ) {
        let this = this.as_pointer();
        let _a1 = _a1.as_pointer();
        ({
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__reset(
                LvalueRef::bind(this.clone()),
                (p).clone(),
            )
        });
    }
}
impl Default for std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
    fn default() -> Self {
        {
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_ {
                pointer_: Ptr::<Data>::null(),
            }
        }
    }
}
impl std_unique_ptr_Data__std_default_delete_Data__ {
    pub fn constructor_1_1(this: Ptr<Self>) {
        field!(this, data_)
            .write(<std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_>::default());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_Data__std_default_delete_Data__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_,
}
impl std_unique_ptr_Data__std_default_delete_Data__ {
    pub fn constructor_6(
        this: Ptr<Self>,
        other: RvalueRef<std_unique_ptr_Data__std_default_delete_Data__>,
    ) {
        let other = other.as_pointer();
        std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::constructor_4_1(
            field_ptr!(this, data_),
            ({
                std_unique_ptr_Data__std_default_delete_Data__::release(LvalueRef::bind(
                    (other).clone(),
                ))
            }),
            LvalueRef::bind(field_ptr!(other, data_)),
            TrueType,
        );
    }
    pub fn operator_arrow(this: LvalueRef<Const<Self>>) -> Ptr<Data> {
        let this = this.const_cast();
        return this.with(|__s| __s.data_.pointer_.clone());
    }
    pub fn release(this: LvalueRef<Self>) -> Ptr<Data> {
        let this = this.as_pointer();
        let mut p: Ptr<Data> = this.with(|__s| __s.data_.pointer_.clone());
        field!(field!(this, data_), pointer_).write(Ptr::<Data>::null());
        return p;
    }
    pub fn reset(this: LvalueRef<Self>, mut p: Ptr<Data>) {
        let this = this.as_pointer();
        ({
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__reset(
                LvalueRef::bind(field_ptr!(this, data_)),
                (p).clone(),
            )
        });
    }
}
impl Destructible for std_unique_ptr_Data__std_default_delete_Data__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__destroy(
                    LvalueRef::bind(field_ptr!(this, data_)),
                    this.with(|__s| __s.data_.pointer_.clone()),
                )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Data>::null());
    }
}
impl MoveAssignable for std_unique_ptr_Data__std_default_delete_Data__ {
    fn move_assign(
        this: LvalueRef<Self>,
        other: RvalueRef<std_unique_ptr_Data__std_default_delete_Data__>,
    ) -> LvalueRef<std_unique_ptr_Data__std_default_delete_Data__> {
        let this = this.as_pointer();
        let other = other.as_pointer();
        ({
            std___unique_ptr_data_Data_ptr__std_default_delete_Data___true_::__assign_8_struct_Data_ptr_struct_std_default_delete_struct_Data__1 ( LvalueRef::bind(field_ptr!(this , data_) ) , ( { std_unique_ptr_Data__std_default_delete_Data__::release ( LvalueRef::bind((other ).clone()) , ) } ) , LvalueRef ::bind ( field_ptr!(other , data_) ) , )
        });
        return LvalueRef::bind((this).clone());
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(4)]
pub struct Data {
    #[offset(0)]
    pub v: i32,
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord, Destructible, Memberwise)]
#[memberwise(move_assign)]
#[byte_size(16)]
pub struct Holder {
    #[offset(0)]
    #[byte_size(8)]
    pub data: std_unique_ptr_Data__std_default_delete_Data__,
    #[offset(8)]
    pub n: i32,
}
impl Holder {
    pub fn set(this: LvalueRef<Self>, mut p: Ptr<Data>) {
        let this = this.as_pointer();
        ({
            std_unique_ptr_Data__std_default_delete_Data__::reset(
                LvalueRef::bind(field_ptr!(this, data)),
                (p).clone(),
            )
        });
    }
    pub fn constructor_3(this: Ptr<Self>, _a0: RvalueRef<Holder>) {
        let _a0 = _a0.as_pointer();
        std_unique_ptr_Data__std_default_delete_Data__::constructor_6(
            field_ptr!(this, data),
            RvalueRef::bind(field_ptr!(_a0, data)),
        );
        field!(this, n).write({ (*_a0.upgrade().deref()).n });
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_unique_ptr_Data__std_default_delete_Data__::constructor_1_1(field_ptr!(this, data));
        field!(this, n).write(0_i32);
    }
}
libcc2rs::shared_static!(
    pub static trace_0: Value<i32> = Rc::new(RefCell::new(0));
);
pub fn pick_holder_1(mut h: Ptr<Holder>) -> Ptr<Holder> {
    trace_0.with(|rc| *rc.borrow_mut() = ((trace_0.with(|rc| *rc.borrow()) * 10) + 1));
    return h;
}
pub fn make_data_2(mut v: i32) -> Ptr<Data> {
    trace_0.with(|rc| *rc.borrow_mut() = ((trace_0.with(|rc| *rc.borrow()) * 10) + 2));
    return Ptr::alloc(Data { v: v });
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(h, Holder::constructor_1());
    (*h.borrow_mut()).n = 1;
    let mut hp: Ptr<Holder> = (h.as_pointer());
    ({
        std_unique_ptr_Data__std_default_delete_Data__::reset(
            LvalueRef::bind(field_ptr!(hp, data)),
            Ptr::alloc(Data { v: 3 }),
        )
    });
    assert!(
        (({
            std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
                field_ptr!(h.as_pointer(), data),
            ))
        })
        .with(|__s| __s.v)
            == 3)
    );
    ({ Holder::set(LvalueRef::bind(h.as_pointer()), Ptr::alloc(Data { v: 4 })) });
    assert!(
        (({
            std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
                field_ptr!(hp, data),
            ))
        })
        .with(|__s| __s.v)
            == 4)
    );
    {
        let __rhs = hp.with(|__s| __s.n);
        field!(
            ({
                std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
                    field_ptr!(hp, data),
                ))
            }),
            v
        )
        .with_mut(|__v| *__v = *__v + __rhs)
    };
    assert!(
        (({
            std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
                field_ptr!(h.as_pointer(), data),
            ))
        })
        .with(|__s| __s.v)
            == 5)
    );
    ({
        std_unique_ptr_Data__std_default_delete_Data__::reset(
            LvalueRef::bind(field_ptr!(({ pick_holder_1((hp).clone(),) }), data)),
            ({ make_data_2(6) }),
        )
    });
    assert!(
        ((trace_0.with(|rc| *rc.borrow()) == 12)
            && (({
                std_unique_ptr_Data__std_default_delete_Data__::operator_arrow(LvalueRef::bind(
                    field_ptr!(h.as_pointer(), data),
                ))
            })
            .with(|__s| __s.v)
                == 6))
    );
    return 0;
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
pub fn __cpp2rust_init_globals() {
    let _ = trace_0.with(|_| ());
}
