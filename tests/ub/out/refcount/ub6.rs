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
pub struct std_default_delete_int_ptrarrarr_ {}
impl std_default_delete_int_ptrarrarr_ {
    pub fn operator_call_3_int_ptr(this: LvalueRef<Const<Self>>, mut p: Ptr<Ptr<i32>>) {
        let this = this.const_cast();
        const _: () = assert!((8usize > 0_usize), "sizeof(T) > 0");;
        p.delete();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_ {
    #[offset(0)]
    #[byte_size(8)]
    pub pointer_: Ptr<Ptr<i32>>,
}
impl std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: Ptr<Ptr<i32>>) {
        field!(this, pointer_).write((p).clone());
    }
    pub fn __destroy(this: LvalueRef<Self>, mut p: Ptr<Ptr<i32>>) {
        let this = this.as_pointer();
        let deleter: Value<std_default_delete_int_ptrarrarr_> =
            Rc::new(RefCell::new(<std_default_delete_int_ptrarrarr_>::default()));
        std_default_delete_int_ptrarrarr_::operator_call_3_int_ptr(
            LvalueRef::bind(deleter.as_pointer()),
            (p).clone(),
        );
    }
}
impl std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    pub fn constructor_3_1(this: Ptr<Self>, mut p: Ptr<Ptr<i32>>) {
        std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_::constructor_2(
            field_ptr!(this, data_),
            (p).clone(),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[derive(CppRecord)]
#[byte_size(8)]
pub struct std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_,
}
impl std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    pub fn operator_index(this: LvalueRef<Const<Self>>, mut i: usize) -> LvalueRef<Ptr<i32>> {
        let this = this.const_cast();
        return LvalueRef::bind(
            this.with(|__s| __s.data_.pointer_.clone())
                .offset((i) as isize),
        );
    }
}
impl Destructible for std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if !((this.with(|__s| __s.data_.pointer_.clone())).is_null()) {
            ({
                std___unique_ptr_data_int_ptrptr__std_default_delete_int_ptrarrarr___true_::__destroy ( LvalueRef::bind(field_ptr!(this , data_) ) , this .with(|__s| __s . data_ . pointer_ .clone()) , )
            });
        }
        field!(field!(this, data_), pointer_).write(Ptr::<Ptr<i32>>::null());
    }
}
pub fn make_unique_0(
    __return: Ptr<std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__>,
    mut size: usize,
) {
    std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::constructor_3_1(
        __return.clone(),
        Ptr::alloc_array(
            (0..size)
                .map(|_| Ptr::<i32>::null())
                .collect::<Box<[Ptr<i32>]>>(),
        ),
    );
    return;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Trivial)]
#[byte_size(16)]
pub struct Pair {
    #[offset(0)]
    #[byte_size(8)]
    pub x1: Ptr<i32>,
    #[offset(8)]
    #[byte_size(8)]
    pub x2: Ptr<i32>,
}
pub fn mkPair_1(x1: LvalueRef<i32>, x2: LvalueRef<i32>) -> Pair {
    let x1 = x1.as_pointer();
    let x2 = x2.as_pointer();
    return Pair {
        x1: (x1).clone(),
        x2: (x2).clone(),
    };
}
pub fn fill_2(
    arr: LvalueRef<std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__>,
    n1: LvalueRef<i32>,
) {
    let arr = arr.as_pointer();
    let n1 = n1.as_pointer();
    let n2: Value<i32> = Rc::new(RefCell::new((n1.read())));
    let pair: Value<Pair> = Rc::new(RefCell::new(
        ({
            mkPair_1(
                LvalueRef::bind((n1).clone()),
                LvalueRef::bind(n2.as_pointer()),
            )
        }),
    ));
    ({
        std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::operator_index(
            LvalueRef::bind((arr).clone()),
            0_usize,
        )
    })
    .as_pointer()
    .write(({ (*pair.borrow()).x1.clone() }).clone());
    ({
        std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::operator_index(
            LvalueRef::bind((arr).clone()),
            1_usize,
        )
    })
    .as_pointer()
    .write(({ (*pair.borrow()).x2.clone() }).clone());
}
pub fn any_3(
    arr: LvalueRef<std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__>,
    n1: LvalueRef<i32>,
) -> bool {
    let arr = arr.as_pointer();
    let n1 = n1.as_pointer();
    let mut out: bool = false;
    {
        let mut i: i32 = 0;
        'loop_: while ({ i } < { (n1.read()) }) {
            'for_body: {
                out = ( out ) || ( ( ( ((( { std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ :: operator_index ( LvalueRef::bind((arr ).clone()) , ( i as usize ) , ) } ) ).as_pointer().read()) .read() ) == 0 ) ) ;
            }
            i.prefix_inc();
        }
    }
    return out;
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let n: Value<i32> = Rc::new(RefCell::new(2));
    object!(
        arr,
        (std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__),
        |arr| ({ make_unique_0(arr.clone(), { ((*n.borrow()) as usize) },) })
    );
    ({
        fill_2(
            LvalueRef::bind(arr.as_pointer()),
            LvalueRef::bind(n.as_pointer()),
        )
    });
    return (({
        any_3(
            LvalueRef::bind(arr.as_pointer()),
            LvalueRef::bind(n.as_pointer()),
        )
    }) as i32);
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl MoveAssignable for std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__ {
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_unique_ptr_int_ptrarrarr__std_default_delete_int_ptrarrarr__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {}
