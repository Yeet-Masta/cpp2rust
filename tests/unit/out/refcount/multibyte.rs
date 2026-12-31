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
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_const_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_const_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_const_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<Const<i32>>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_reverse_iterator_wchar_t_ptr_ {
    #[offset(0)]
    #[byte_size(8)]
    base_: Ptr<i32>,
}
impl std_reverse_iterator_wchar_t_ptr_ {}
impl IteratorTraits for std_reverse_iterator_wchar_t_ptr_ {
    type DifferenceType = isize;
    type ValueType = i32;
    type Pointer = Ptr<i32>;
    type Reference = LvalueRef<i32>;
    type IteratorCategory = RandomAccessIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
}
impl std_basic_string_view_wchar_t__std_char_traits_wchar_t__ {
    pub fn constructor_3(this: Ptr<Self>, mut chars: Ptr<i32>, mut n: usize) {
        field!(this, data_).write((chars).clone());
        field!(this, size_).write(n);
    }
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_12_1(
        this: Ptr<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_61_const_char_ptr_void ( LvalueRef::bind(this.clone()) , (first ).clone() , (last ).clone() , )
        });
    }
}
libcc2rs::shared_static!(
    pub static npos_1: Value<usize> = Rc::new(RefCell::new((-1_i32 as usize)));
);
pub type anon_2 = usize;
pub const anon_2___local: anon_2 = 3;
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(CppRecord)]
#[byte_size(32)]
pub struct std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    #[offset(0)]
    #[byte_size(8)]
    data_: Ptr<i32>,
    #[offset(8)]
    size_: usize,
    #[offset(16)]
    capacity_: usize,
    #[offset(24)]
    empty_: i32,
    #[offset(28)]
    #[byte_size(1)]
    allocator_: CxxAllocator<i32>,
}
impl std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(CxxAllocator::zero_init());
    }
    pub fn constructor_2(this: Ptr<Self>, allocator: LvalueRef<Const<CxxAllocator<i32>>>) {
        let allocator = allocator.const_cast();
        field!(this, data_).write(Ptr::<i32>::null());
        field!(this, size_).write(0_usize);
        field!(this, capacity_).write(0_usize);
        field!(this, empty_).write(0_i32);
        field!(this, allocator_).write(Default::default());
    }
    pub fn constructor_9(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                n,
            )
        });
    }
    pub fn constructor_10(
        this: Ptr<Self>,
        mut chars: Ptr<i32>,
        allocator: LvalueRef<Const<CxxAllocator<i32>>>,
    ) {
        let allocator = allocator.const_cast();
        std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_2(
            this.clone(),
            LvalueRef::bind((allocator).clone()),
        );
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56(
                LvalueRef::bind(this.clone()),
                (chars).clone(),
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , )
                }),
            )
        });
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return this.with(|__s| __s.size_);
    }
    pub fn max_size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((((18446744073709551615 as usize).wrapping_div(2_usize) as u64)
            .wrapping_div((::std::mem::size_of::<i32>() as u64)) as u64)
            .wrapping_sub(1_u64) as usize);
    }
    pub fn capacity(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return if (this.with(|__s| __s.capacity_) > (anon_2___local as usize)) {
            this.with(|__s| __s.capacity_)
        } else {
            (anon_2___local as usize)
        };
    }
    pub fn append_56(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
        mut n: usize,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            let mut old_capacity: usize = this.with(|__s| __s.capacity_);
            let mut old: Ptr<i32> = ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__grow(
                    LvalueRef::bind(this.clone()),
                    (this.with(|__s| __s.size_)).wrapping_add(n),
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , (old ).clone() , old_capacity , )
            });
        } else {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                    this.with(|__s| __s.data_.clone())
                        .offset((this.with(|__s| __s.size_)) as isize),
                    (chars).clone(),
                    n,
                )
            });
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn append_57(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , (chars ).clone() , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__length ( (chars ).clone() , ) } ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_58(
        this: LvalueRef<Self>,
        other: LvalueRef<
            Const<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>,
        >,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        let other = other.const_cast();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_56 ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113 ( LvalueRef::bind((other ).clone()) , ) } ) , other.with(|__s| __s . size_ ) , ) } ) ).as_pointer() ) ;
    }
    pub fn append_60(
        this: LvalueRef<Self>,
        mut n: usize,
        mut c: i32,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        if (n > (this.with(|__s| __s.capacity_)).wrapping_sub(this.with(|__s| __s.size_))) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__reallocate ( LvalueRef::bind(this.clone()) , ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , ) } ) , )
            });
        }
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(
                        this.with(|__s| __s.data_.clone()),
                        (this.with(|__s| __s.size_)).wrapping_add(i)
                    )
                    .write(c);
                }
                i.prefix_inc();
            }
        }
        if (n != 0_usize) {
            ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__set_size ( LvalueRef::bind(this.clone()) , ( this .with(|__s| __s . size_ ) ) . wrapping_add ( n ) , )
            });
        }
        return LvalueRef::bind((this).clone());
    }
    pub fn operator_add_assign_66(
        this: LvalueRef<Self>,
        mut chars: Ptr<i32>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_57 ( LvalueRef::bind(this.clone()) , chars , ) } ) ).as_pointer() ) ;
    }
    pub fn push_back(this: LvalueRef<Self>, mut c: i32) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_60(
                LvalueRef::bind(this.clone()),
                1_usize,
                c,
            )
        });
    }
    pub fn c_str(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::data_113(
                LvalueRef::bind(this.clone()),
            )
        });
    }
    pub fn data_113(this: LvalueRef<Const<Self>>) -> Ptr<i32> {
        let this = this.const_cast();
        return if !(this.with(|__s| __s.data_.clone())).is_null() {
            this.with(|__s| __s.data_.clone())
        } else {
            (field_ptr!(this, empty_))
        };
    }
    fn __length(mut chars: Ptr<i32>) -> usize {
        let mut n: usize = 0_usize;
        'loop_: while {
            temporary!(__tmp_0: Value<i32 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            !({
                temporary!(__tmp_0 = Rc::new(RefCell::new(0_i32)));
                char_traits_eq_3(
                    LvalueRef::bind(chars.offset((n) as isize)),
                    LvalueRef::bind(__tmp_0.as_pointer()),
                )
            })
        } {
            n.prefix_inc();
        }
        return n;
    }
    fn __copy(mut to: Ptr<i32>, mut from: Ptr<i32>, mut n: usize) {
        {
            let mut i: usize = 0_usize;
            'loop_: while (i < n) {
                'for_body: {
                    elem!(to, i).write((elem!(from, i).read()));
                }
                i.prefix_inc();
            }
        }
    }
    fn __set_size(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        field!(this, size_).write(n);
        if !(this.with(|__s| __s.data_.clone())).is_null() {
            elem!(this.with(|__s| __s.data_.clone()), n).write(0_i32);
        }
    }
    fn __allocate(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        {
            return Ptr::alloc_array(
                (0..(n).wrapping_add(1_usize))
                    .map(|_| 0_i32)
                    .collect::<Box<[i32]>>(),
            );
        }
        panic!("ub: non-void function does not return a value")
    }
    fn __deallocate(this: LvalueRef<Self>, mut allocated: Ptr<i32>, mut n: usize) {
        let this = this.as_pointer();
        {
            allocated.delete();
        }
    }
    fn __next_capacity(this: LvalueRef<Const<Self>>, mut n: usize) -> usize {
        let this = this.const_cast();
        if (n
            > ({
                std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::max_size ( LvalueRef::bind(this.clone()) , )
            }))
        {
            std::process::abort();
        }
        return if ( ( n < ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) ) ) && ( ( n > ( anon_2___local as usize ) ) ) { ( 2_usize ) . wrapping_mul ( ( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::capacity ( LvalueRef::bind(this.clone()) , ) } ) ) } else { n } ;
    }
    fn __grow(this: LvalueRef<Self>, mut n: usize) -> Ptr<i32> {
        let this = this.as_pointer();
        let mut capacity: usize = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__next_capacity ( LvalueRef::bind(this.clone()) , n , )
        });
        let mut grown: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                capacity,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (grown).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        field!(this, capacity_).write(capacity);
        let mut old: Ptr<i32> = this.with(|__s| __s.data_.clone());
        field!(this, data_).write((grown).clone());
        return old;
    }
    fn __reallocate(this: LvalueRef<Self>, mut n: usize) {
        let this = this.as_pointer();
        let mut moved: Ptr<i32> = ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__allocate(
                LvalueRef::bind(this.clone()),
                n,
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__copy(
                (moved).clone(),
                this.with(|__s| __s.data_.clone()),
                this.with(|__s| __s.size_),
            )
        });
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        field!(this, data_).write((moved).clone());
        field!(this, capacity_).write(n);
    }
    pub fn append_61_const_char_ptr_void(
        this: LvalueRef<Self>,
        mut first: Ptr<i8>,
        mut last: Ptr<i8>,
    ) -> LvalueRef<std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__>
    {
        let this = this.as_pointer();
        object!(chars, std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_1());
        'loop_: while ({ (first).clone() } != { (last).clone() }) {
            'for_body: {
                ({
                    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::push_back ( LvalueRef::bind(chars .as_pointer() ) , ( ( first .read() ) as i32 ) , )
                });
            }
            first.prefix_inc();
        }
        return LvalueRef ::bind ( (( { std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::append_58 ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( chars .as_pointer() ) , ) } ) ).as_pointer() ) ;
    }
}
impl Destructible for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ {
    fn destroy(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::__deallocate ( LvalueRef::bind(this.clone()) , this .with(|__s| __s . data_ .clone()) , this .with(|__s| __s . capacity_ ) , )
        });
        Destructible::destroy(ReferenceBinding::bind_lvalue(field_ptr!(this, allocator_)));
    }
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    let w: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..20).map(|_| 0_i32).collect::<Box<[i32]>>()));
    let mut n: usize = libcc2rs::c_mbstowcs(
        (w.decay()),
        (Ptr::<i8>::from_string_literal(b"abc")),
        (20_usize),
    );
    printf!(
        b"%zu %d %zu\n",
        n,
        { (((*w.borrow())[(2) as usize] == (99 as i32)) as i32) },
        libcc2rs::c_mbstowcs(
            (Ptr::<i32>::null()),
            (Ptr::<i8>::from_string_literal(b"four")),
            (0_usize)
        )
    );
    let b: Value<Box<[i8]>> = Rc::new(RefCell::new((0..20).map(|_| 0_i8).collect::<Box<[i8]>>()));
    n = libcc2rs::c_wcstombs(
        (b.decay()),
        (Ptr::<i32>::from_string_literal(&[120 as i32, 121 as i32, 122 as i32, 0 as i32])),
        (20_usize),
    );
    printf!(b"%zu %s\n", n, b.decay());
    let c: Value<i32> = Rc::new(RefCell::new(0_i32));
    let mut len: i32 = libcc2rs::c_mbtowc(
        (c.as_pointer()),
        (Ptr::<i8>::from_string_literal(b"q")),
        (1_usize),
    );
    printf!(
        b"%d %d %d %d\n",
        len,
        { (((*c.borrow()) == (113 as i32)) as i32) },
        libcc2rs::c_wctomb((b.decay()), (114 as i32)),
        ((((*b.borrow())[(0) as usize] as i32) == (('r' as i8) as i32)) as i32)
    );
    printf!(
        b"%d %d %d\n",
        libcc2rs::c_mblen((Ptr::<i8>::from_string_literal(b"ab")), (2_usize)),
        ((libcc2rs::c_api::btowc((('a' as i8) as i32)) == ((97 as i32) as u32)) as i32),
        libcc2rs::c_api::wctob(((122 as i32) as u32))
    );
    printf!(
        b"%zu %d\n",
        libcc2rs::wide(
            &(Ptr::<i32>::from_string_literal(&[
                102 as i32, 111 as i32, 117 as i32, 114 as i32, 0 as i32,
            ]))
        )
        .len(),
        ((libcc2rs::c_wcscmp(
            (Ptr::<i32>::from_string_literal(&[97 as i32, 0 as i32,])),
            (Ptr::<i32>::from_string_literal(&[98 as i32, 0 as i32,]))
        ) < 0) as i32)
    );
    printf!(
        b"%d %s\n",
        (((libcc2rs::c_setlocale((6), (Ptr::<i8>::from_string_literal(b"no_SUCH")))).is_null())
            as i32),
        libcc2rs::c_setlocale((6), (Ptr::<i8>::null()))
    );
    printf!(
        b"%d\n",
        ((libcc2rs::c_mbstowcs(
            (w.decay()),
            (Ptr::<i8>::from_string_literal(b"\xff")),
            (5_usize)
        ) == (-1_i32 as usize)) as i32)
    );
    if !(libcc2rs::c_setlocale((6), (Ptr::<i8>::from_string_literal(b"C.UTF-8")))).is_null() {
        n = libcc2rs::c_mbstowcs(
            (w.decay()),
            (Ptr::<i8>::from_string_literal(b"\xc3\xa9\xe2\x82\xac!")),
            (20_usize),
        );
        printf!(
            b"%zu %x %x\n",
            n,
            ((*w.borrow())[(0) as usize] as u32),
            ((*w.borrow())[(1) as usize] as u32)
        );
        n = libcc2rs::c_wcstombs((b.decay()), (w.decay()), (4_usize));
        printf!(
            b"%zu %zu %.*s\n",
            n,
            libcc2rs::c_wcstombs((Ptr::<i8>::null()), (w.decay()), (0_usize)),
            (n as i32),
            b.decay()
        );
        printf!(
            b"%d %d\n",
            libcc2rs::c_mblen((Ptr::<i8>::from_string_literal(b"\xe2\x82\xac")), (6_usize)),
            libcc2rs::c_mbtowc(
                (c.as_pointer()),
                (Ptr::<i8>::from_string_literal(b"\xe2\x82\xac")),
                (2_usize)
            )
        );
    }
    let end: Value<Ptr<i32>> = Rc::new(RefCell::new(Ptr::<i32>::null()));
    let mut u: u64 = libcc2rs::c_wcstoul(
        (Ptr::<i32>::from_string_literal(&[
            102 as i32, 102 as i32, 32 as i32, 114 as i32, 101 as i32, 115 as i32, 116 as i32,
            0 as i32,
        ])),
        (end.as_pointer()),
        (16),
    );
    let mut ll: i64 = libcc2rs::c_wcstol(
        (Ptr::<i32>::from_string_literal(&[45 as i32, 49 as i32, 50 as i32, 0 as i32])),
        (Ptr::<Ptr<i32>>::null()),
        (10),
    );
    printf!(
        b"%lu %d %lld %.1f\n",
        u,
        { ((((*end.borrow()).read()) == (32 as i32)) as i32) },
        ll,
        ((libcc2rs::c_wcstof(
            (Ptr::<i32>::from_string_literal(&[49 as i32, 46 as i32, 53 as i32, 0 as i32,])),
            (Ptr::<Ptr<i32>>::null())
        )) as f64)
    );
    printf!(
        b"%zu %zu %d\n",
        libcc2rs::c_wcsspn(
            (Ptr::<i32>::from_string_literal(&[
                97 as i32, 97 as i32, 98 as i32, 99 as i32, 0 as i32,
            ])),
            (Ptr::<i32>::from_string_literal(&[97 as i32, 98 as i32, 0 as i32,]))
        ),
        libcc2rs::c_wcscspn(
            (Ptr::<i32>::from_string_literal(&[
                120 as i32, 121 as i32, 122 as i32, 44 as i32, 0 as i32,
            ])),
            (Ptr::<i32>::from_string_literal(&[44 as i32, 59 as i32, 0 as i32,]))
        ),
        (((libcc2rs::c_wcspbrk(
            (Ptr::<i32>::from_string_literal(&[97 as i32, 59 as i32, 98 as i32, 0 as i32,])),
            (Ptr::<i32>::from_string_literal(&[59 as i32, 0 as i32,]))
        )
        .read())
            == (59 as i32)) as i32)
    );
    let mut copy: Ptr<i32> = libcc2rs::c_wcsdup(
        (Ptr::<i32>::from_string_literal(&[100 as i32, 117 as i32, 112 as i32, 0 as i32])),
    );
    printf!(b"%ls\n", (copy).clone());
    libcc2rs::c_free(((copy).to_any()));
    let out: Value<Box<[i32]>> =
        Rc::new(RefCell::new((0..16).map(|_| 0_i32).collect::<Box<[i32]>>()));
    len = libcc2rs::c_swprintf(
        (out.decay()),
        (16_usize),
        (Ptr::<i32>::from_string_literal(&[
            37 as i32, 100 as i32, 45 as i32, 37 as i32, 108 as i32, 115 as i32, 45 as i32,
            37 as i32, 115 as i32, 0 as i32,
        ])),
        &Box::<[VaArg]>::from([
            (7).into(),
            (Ptr::<i32>::from_string_literal(&[119 as i32, 0 as i32])).into(),
            (Ptr::<i8>::from_string_literal(b"n")).into(),
        ]),
    );
    printf!(b"%d %ls\n", len, out.decay());
    printf!(
        b"%d\n",
        ((libcc2rs::c_swprintf(
            (out.decay()),
            (3_usize),
            (Ptr::<i32>::from_string_literal(&[37 as i32, 100 as i32, 0 as i32,])),
            &Box::<[VaArg]>::from([(12345).into(),])
        ) < 0) as i32)
    );
    object!(
        ws,
        (std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__),
        |ws| {
            temporary!(__tmp_1: Value<CxxAllocator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::constructor_10(ws.clone(), Ptr::<i32 >::from_string_literal(&[119 as i32 , 105 as i32 , 100 as i32 , 101 as i32 , 0 as i32 , ] ) , LvalueRef::bind(temporary!(__tmp_1 = Rc::new(RefCell::new(CxxAllocator::zero_init() ))) ))
        }
    );
    std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__ :: operator_add_assign_66 ( LvalueRef::bind(ws .as_pointer() ) , Ptr::<i32 >::from_string_literal(&[32 as i32 , 115 as i32 , 116 as i32 , 114 as i32 , 105 as i32 , 110 as i32 , 103 as i32 , 0 as i32 , ] ) , ) ;
    printf!(
        b"%ls %zu\n",
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::c_str(
                LvalueRef::bind(ws.as_pointer()),
            )
        }),
        ({
            std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::size(
                LvalueRef::bind(ws.as_pointer()),
            )
        })
    );
    libcc2rs::c_fclose((libcc2rs::c_stdout()));
    0
}
pub fn char_traits_eq_3(a: LvalueRef<Const<i32>>, b: LvalueRef<Const<i32>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return ({ (a.read()) } == { (b.read()) });
}
libcc2rs::foreign_struct!(sigval);
libcc2rs::foreign_struct!(itimerspec);
impl CopyAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::copy_assign is never defined"
        )
    }
}
impl MoveAssignable
    for std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__
{
    fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> {
        unreachable!(
            "std_basic_string_wchar_t__std_char_traits_wchar_t___std_allocator_wchar_t__::move_assign is never defined"
        )
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = npos_1.with(|_| ());
}
