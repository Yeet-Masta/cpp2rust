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
pub struct std_less_std_basic_string_char__ {}
impl std_less_std_basic_string_char__ {
    pub fn operator_call(
        this: LvalueRef<Const<Self>>,
        a: LvalueRef<Const<Vec<i8>>>,
        b: LvalueRef<Const<Vec<i8>>>,
    ) -> bool {
        let this = this.const_cast();
        let a = a.const_cast();
        let b = b.const_cast();
        return (*a.upgrade().deref())
            .compare_chars((*b.upgrade().deref()).chars())
            .is_lt();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_istreambuf_iterator_char____proxy {
    #[offset(0)]
    value_: i8,
    #[offset(8)]
    #[byte_size(8)]
    buffer_: Ptr<Stream>,
}
impl std_istreambuf_iterator_char____proxy {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_istreambuf_iterator_char__std_char_traits_char__ {
    #[offset(0)]
    #[byte_size(8)]
    buffer_: Ptr<Stream>,
}
impl std_istreambuf_iterator_char__std_char_traits_char__ {
    pub fn constructor_2(this: Ptr<Self>, stream: LvalueRef<Stream>) {
        let stream = stream.as_pointer();
        field!(this, buffer_).write(BufferPointer::buffer(&(stream)));
    }
    pub fn operator_deref(this: LvalueRef<Const<Self>>) -> i8 {
        let this = this.const_cast();
        return (field!(this, buffer_)
            .cloned()
            .with_mut(|__v: &mut Stream| __v.buffer_peek())) as i8;
    }
    pub fn operator_inc_6(
        this: LvalueRef<Self>,
    ) -> LvalueRef<std_istreambuf_iterator_char__std_char_traits_char__> {
        let this = this.as_pointer();
        field!(this, buffer_)
            .cloned()
            .with_mut(|__v: &mut Stream| __v.buffer_next());
        return LvalueRef::bind((this).clone());
    }
}
impl IteratorTraits for std_istreambuf_iterator_char__std_char_traits_char__ {
    type DifferenceType = i64;
    type ValueType = i8;
    type Pointer = Ptr<i8>;
    type Reference = i8;
    type IteratorCategory = InputIteratorTag;
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(32)]
pub struct std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___
{
    #[offset(0)]
    #[byte_size(24)]
    c: CxxVector<Vec<i8>>,
    #[offset(24)]
    #[byte_size(1)]
    comp: std_less_std_basic_string_char__,
}
impl std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___ { pub  fn constructor_1(this: Ptr<Self>, ) { CxxVector::construct( field_ptr!(this, c) , ()) ;
field!(this, comp).write(<std_less_std_basic_string_char__ >::default() ); } pub fn empty ( this: LvalueRef<Const<Self>> , ) -> bool { let this = this.const_cast(); return ((*this .upgrade().deref()) . c ).empty() ;
} pub fn top ( this: LvalueRef<Const<Self>> , ) -> LvalueRef<Const<Vec<i8> >> { let this = this.const_cast(); return LvalueRef ::bind (  { ((*this .upgrade().deref()) . c ).front() }  ) ;
} pub fn push_18 ( this: LvalueRef<Self> , value: RvalueRef<Vec<i8> >, ) { let this = this.as_pointer(); let value = value.as_pointer(); CxxVector::push_back((field_ptr!(this , c) ).bind_lvalue(), ((value ).clone()).bind_rvalue()) ;
{ temporary!(__tmp_0: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_1: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_0 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_1 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); push_heap_0 ( ParameterObject::bind(__tmp_0.as_pointer()) , ParameterObject::bind(__tmp_1.as_pointer()) , field!(this , comp).read() , ) }   } ;
} pub fn pop ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { temporary!(__tmp_2: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_3: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_2 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).begin() ))); temporary!(__tmp_3 = Rc::new(RefCell::new(((*this .upgrade().deref()) . c ).end() ))); pop_heap_1 ( ParameterObject::bind(__tmp_2.as_pointer()) , ParameterObject::bind(__tmp_3.as_pointer()) , field!(this , comp).read() , ) }   } ;
CxxVector::pop_back((field_ptr!(this , c) ).bind_lvalue()) ;
} pub  fn constructor_16(this: Ptr<Self>, _a0: RvalueRef<std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___ >, ) { let _a0 = _a0.as_pointer(); CxxVector::construct( field_ptr!(this, c) , ((field_ptr!(_a0 , c) ).bind_rvalue(),)) ;
field!(this, comp).write({ (*_a0.upgrade().deref()) . comp  } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(8)]
pub struct P {
    #[offset(0)]
    pub k: i32,
    #[offset(4)]
    pub v: i32,
}
pub fn less_2(a: LvalueRef<Const<P>>, b: LvalueRef<Const<P>>) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    return { field!(a, k).read() } < { field!(b, k).read() };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    object!(mut v, CxxVector<P>, |v| CxxVector::construct(v, ()));
    {
        let mut i: i32 = 0;
        'loop_: while i < 20 {
            'for_body: {
                CxxVector::push_back(
                    &mut v,
                    P {
                        k: ((i * 7) % 5),
                        v: i,
                    },
                );
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_4: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_5: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_4 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_5 = Rc::new(RefCell::new((v).end())));
            make_heap_3(
                ParameterObject::bind(__tmp_4.as_pointer()),
                ParameterObject::bind(__tmp_5.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%d:%d ", field!(p, k).read(), field!(p, v).read());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        temporary!(__tmp_6: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_7: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_6 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_7 = Rc::new(RefCell::new((v).end())));
            pop_heap_4(
                ParameterObject::bind(__tmp_6.as_pointer()),
                ParameterObject::bind(__tmp_7.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
            )
        }
    };
    (v).back().write(P { k: 2, v: 99 });
    {
        temporary!(__tmp_8: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_9: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_8 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_9 = Rc::new(RefCell::new((v).end())));
            push_heap_5(
                ParameterObject::bind(__tmp_8.as_pointer()),
                ParameterObject::bind(__tmp_9.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%d:%d ", field!(p, k).read(), field!(p, v).read());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        temporary!(__tmp_10: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_11: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_10 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_11 = Rc::new(RefCell::new((v).end())));
            sort_heap_6(
                ParameterObject::bind(__tmp_10.as_pointer()),
                ParameterObject::bind(__tmp_11.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%d:%d ", field!(p, k).read(), field!(p, v).read());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        let mut i: i32 = 0;
        'loop_: while i < 20 {
            'for_body: {
                let __rhs = P {
                    k: ((i * 7) % 5),
                    v: i,
                };
                (v).element(i as usize).write(__rhs);
            }
            i.prefix_inc();
        }
    }
    {
        temporary!(__tmp_12: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_14: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_13: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_15: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_12 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_13, {
                let __n: Value<isize> = Rc::new(RefCell::new(7_isize));
                Addition::addition(
                    __tmp_13.as_pointer(),
                    (temporary!(__tmp_14 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            temporary!(__tmp_15 = Rc::new(RefCell::new((v).end())));
            partial_sort_7(
                ParameterObject::bind(__tmp_12.as_pointer()),
                ParameterObject::bind(__tmp_13.as_pointer()),
                ParameterObject::bind(__tmp_15.as_pointer()),
                FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%d:%d ", field!(p, k).read(), field!(p, v).read());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    object!(mut w, CxxVector<P>, |w| CxxVector::construct(w, (6_usize,)));
    {
        temporary!(__tmp_16: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_17: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_18: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_19: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<P>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                temporary!(__tmp_16 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_17 = Rc::new(RefCell::new((v).end())));
                temporary!(__tmp_18 = Rc::new(RefCell::new((w).begin())));
                temporary!(__tmp_19 = Rc::new(RefCell::new((w).end())));
                partial_sort_copy_8(
                    __v.as_pointer(),
                    ParameterObject::bind(__tmp_16.as_pointer()),
                    ParameterObject::bind(__tmp_17.as_pointer()),
                    ParameterObject::bind(__tmp_18.as_pointer()),
                    ParameterObject::bind(__tmp_19.as_pointer()),
                    FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
                )
            };
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((w).begin()));
        let __end1: Value<RandomAccessIterator<P>> = Rc::new(RefCell::new((w).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let p: Ptr<P> = (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                .as_pointer();
            printf!(b"%d:%d ", field!(p, k).read(), field!(p, v).read());
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    object!(
        mm,
        (
            Value<RandomAccessIterator<P>>,
            Value<RandomAccessIterator<P>>
        ),
        |mm| {
            temporary!(__tmp_20: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_21: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(__tmp_20 = Rc::new(RefCell::new((v).begin())));
                temporary!(__tmp_21 = Rc::new(RefCell::new((v).end())));
                minmax_element_9(
                    mm.clone(),
                    ParameterObject::bind(__tmp_20.as_pointer()),
                    ParameterObject::bind(__tmp_21.as_pointer()),
                    FnPtr::<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>::new(less_2),
                )
            }
        }
    );
    {
        temporary!(__tmp_23: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_25: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d %d\n",
            (match (temporary!(__tmp_23 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_22,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ({ (*mm.borrow()).0.as_pointer() }).bind_lvalue_const(),
                            ((__tmp_22).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32,
            (match (temporary!(__tmp_25 = Rc::new(RefCell::new((v).begin()))),) {
                (__tmp_24,) => {
                    {
                        let __r: Value<isize> = Rc::new(RefCell::new(0));
                        Subtraction::subtraction(
                            __r.as_pointer(),
                            ({ (*mm.borrow()).1.as_pointer() }).bind_lvalue_const(),
                            ((__tmp_24).clone()).bind_lvalue_const(),
                        );
                        __r.as_pointer().read()
                    }
                }
            }) as i32
        )
    };
    let calls: Value<i32> = Rc::new(RefCell::new(0));
    {
        temporary!(__tmp_26: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_27: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_26 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_27 = Rc::new(RefCell::new((v).end())));
            is_partitioned_10(
                ParameterObject::bind(__tmp_26.as_pointer()),
                ParameterObject::bind(__tmp_27.as_pointer()),
                lambda!(
                    {
                        let calls: Ptr<i32> = calls.as_pointer();
                    },
                    |p: LvalueRef<Const<P>>| -> bool {
                        let p = p.const_cast();
                        calls.with_mut(|__v| {
                            __v.prefix_inc();
                        });
                        return field!(p, k).read() < 2;
                    }
                ),
            )
        }
    };
    printf!(b"%d\n", *calls.borrow());
    object!(mut b, CxxVector<bool>, |b| CxxVector::construct(
        b,
        (((Rc::new(RefCell::new(CxxInitializerList::new(
            (Rc::new(RefCell::new(Box::<[_]>::from([
                true, false, true, false, false, true,
            ]))))
            .decay(),
            6
        ))))
        .as_pointer())
        .bind_parameter_object(),)
    ));
    {
        temporary!(__tmp_28: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_28 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_29 = Rc::new(RefCell::new((b).end())));
            make_heap_11(
                ParameterObject::bind(__tmp_28.as_pointer()),
                ParameterObject::bind(__tmp_29.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_30: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_31: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_30 = Rc::new(RefCell::new((b).begin())));
            temporary!(__tmp_31 = Rc::new(RefCell::new((b).end())));
            sort_heap_12(
                ParameterObject::bind(__tmp_30.as_pointer()),
                ParameterObject::bind(__tmp_31.as_pointer()),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((b).begin()));
        let __end1: Value<RandomAccessIterator<bool>> = Rc::new(RefCell::new((b).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: bool =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const())
                    .as_pointer())
                .read();
            printf!(b"%d", x as i32);
        }
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    let c: Value<Box<[i8]>> = Rc::new(RefCell::new(i8::array_from_literal(b"xy\0")));
    {
        temporary!(__tmp_32: Value<i8 > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_32 = Rc::new(RefCell::new('z' as i8)));
            fill_n_13(c.decay(), true, LvalueRef::bind(__tmp_32.as_pointer()))
        }
    };
    {
        let mut __bytes = (c.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    object!(q, std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::constructor_1());
    {
        temporary!(__tmp_34: Value<Box<[ Ptr< i8 > ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_33: Value<CxxInitializerList<Ptr< i8 >> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        let __range1: Ptr<CxxInitializerList<Ptr<i8>>> = temporary!(
            __tmp_33 = Rc::new(RefCell::new(CxxInitializerList::new(
                temporary!(
                    __tmp_34 = Rc::new(RefCell::new(Box::<[_]>::from([
                        Ptr::<i8>::from_string_literal(b"b"),
                        Ptr::<i8>::from_string_literal(b"d"),
                        Ptr::<i8>::from_string_literal(b"a"),
                        Ptr::<i8>::from_string_literal(b"c"),
                        Ptr::<i8>::from_string_literal(b"e"),
                    ])))
                )
                .decay(),
                5
            )))
        );
        let __begin1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).begin() }));
        let __end1: Value<Ptr<Ptr<i8>>> =
            Rc::new(RefCell::new({ (*__range1.upgrade().deref()).end() }));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut s: Ptr<i8> = (*__begin1.borrow()).read();
            {
                temporary!(__tmp_35: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_35 = Rc::new(RefCell::new({
                            let mut __bytes = (s).to_c_bytes();
                            __bytes.push(0);
                            __bytes
                        }))
                    );
                    std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::push_18 ( LvalueRef::bind(q .as_pointer() ) , RvalueRef ::bind ( __tmp_35.as_pointer() ) , )
                }
            };
        }
    }
    'loop_: while !({
        std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::empty ( LvalueRef::bind(q .as_pointer() ) , )
    }) {
        printf!( b"%s" ,  (  { std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::top ( LvalueRef::bind(q .as_pointer() ) , ) }   ).const_cast() .decay()  );
        {
            std_priority_queue_std_basic_string_char___std_vector_std_basic_string_char___std_allocator_std_basic_string_char_____std_less_std_basic_string_char___::pop ( LvalueRef::bind(q .as_pointer() ) , )
        };
    }
    {
        let mut __bytes = (Ptr::<i8>::from_string_literal(b"")).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    printf!(
        b"%.10g %.10g\n",
        { hypot_14(2_f64, 3_f64, 6_f64,) },
        ({ hypot_15(1, 2_f32, 2,) }) as f64
    );
    let ss: Value<Stream> = Rc::new(RefCell::new({
        temporary!(__tmp_36: Value<Vec<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        Stream::from_bytes(
            string_bytes(
                &(*temporary!(
                    __tmp_36 = Rc::new(RefCell::new({
                        let mut __bytes = (Ptr::<i8>::from_string_literal(b"12345 6")).to_c_bytes();
                        __bytes.push(0);
                        __bytes
                    }))
                )
                .upgrade()
                .deref()),
            ),
            (Stream::OUT) | (Stream::IN),
        )
    }));
    let _dtor_ss = DestroyGuard::new(&ss);
    let o: Value<Vec<i8>> = Rc::new(RefCell::new(
        vec!['0' as i8; (5_usize) as usize]
            .iter()
            .cloned()
            .chain(std::iter::once(0))
            .collect::<Vec<_>>(),
    ));
    let _dtor_o = DestroyGuard::new(&o);
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let _first: std_istreambuf_iterator_char__std_char_traits_char__ = {
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(ss.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                temporary!(__tmp_37 = Rc::new(RefCell::new(RandomAccessIterator::Vec(o.decay()))));
                copy_n_16(
                    __v.as_pointer(),
                    _first,
                    2,
                    ParameterObject::bind(__tmp_37.as_pointer()),
                )
            };
        }
    };
    {
        let mut __bytes = (o.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    {
        temporary!(__tmp_39: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<i8> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            let __v: Value<RandomAccessIterator<i8>> =
                Rc::new(RefCell::new(ZeroInitialization::zero_init()));
            {
                let _first: std_istreambuf_iterator_char__std_char_traits_char__ = {
                    let __v: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
                        Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                    std_istreambuf_iterator_char__std_char_traits_char__::constructor_2(
                        __v.as_pointer(),
                        LvalueRef::bind(ss.as_pointer()),
                    );
                    Rc::try_unwrap(__v).ok().unwrap().into_inner()
                };
                temporary!(__tmp_38, {
                    let __n: Value<isize> = Rc::new(RefCell::new(2_isize));
                    Addition::addition(
                        __tmp_38.as_pointer(),
                        (temporary!(
                            __tmp_39 = Rc::new(RefCell::new(RandomAccessIterator::Vec(o.decay())))
                        ))
                        .bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                });
                copy_n_16(
                    __v.as_pointer(),
                    _first,
                    3,
                    ParameterObject::bind(__tmp_38.as_pointer()),
                )
            };
        }
    };
    {
        let mut __bytes = (o.decay()).to_c_u8_bytes();
        __bytes.push(b'\n');
        match libcc2rs::c_stdout().write_stream(&__bytes) == __bytes.len() {
            true => __bytes.len() as i32,
            false => -1,
        }
    };
    0
}
thread_local!(
    pub static value_17: Value<bool> = Rc::new(RefCell::new(true));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct cpp2rust_library_is_streambuf_iterator_std_istreambuf_iterator_char__std_char_traits_char___
{}
pub fn copy_n_16(
    __return: Ptr<RandomAccessIterator<i8>>,
    first: std_istreambuf_iterator_char__std_char_traits_char__,
    mut n: i32,
    out: ParameterObject<RandomAccessIterator<i8>>,
) {
    let out = out.as_pointer();
    let first: Value<std_istreambuf_iterator_char__std_char_traits_char__> =
        Rc::new(RefCell::new(first));
    let mut count: i64 = n as i64;
    if count <= 0_i64 {
        Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
        return;
    }
    'loop_: while true {
        let __rhs = {
            std_istreambuf_iterator_char__std_char_traits_char__::operator_deref(LvalueRef::bind(
                first.as_pointer(),
            ))
        };
        (Indirection::indirection(((out).clone()).bind_lvalue_const()))
            .as_pointer()
            .write(__rhs);
        PrefixIncrement::prefix_increment(((out).clone()).bind_lvalue()).as_pointer();
        if (*count.prefix_dec()) == 0_i64 {
            {
                std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(
                    LvalueRef::bind(first.as_pointer()),
                );
            }
            Constructor::construct(__return.clone(), (((out).clone()).bind_rvalue(),));
            return;
        }
        std_istreambuf_iterator_char__std_char_traits_char__::operator_inc_6(LvalueRef::bind(
            first.as_pointer(),
        ));
    }
    panic!("ub: non-void function does not return a value")
}
pub fn fill_n_13(mut first: Ptr<i8>, mut n: bool, value: LvalueRef<Const<i8>>) -> Ptr<i8> {
    let value = value.const_cast();
    {
        let mut i: i64 = n as i64;
        'loop_: while i > 0_i64 {
            'for_body: {
                first.write(value.read());
                first.prefix_inc();
            }
            i.prefix_dec();
        }
    }
    return first;
}
pub fn is_partitioned_10(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    pred: FnPtr<fn(LvalueRef<Const<P>>) -> bool>,
) -> bool {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let pred: Value<FnPtr<fn(LvalueRef<Const<P>>) -> bool>> = Rc::new(RefCell::new(pred));
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && ({
        (*pred.borrow()).call(LvalueRef::bind(
            (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
        ))
    }) {
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return true;
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                (*pred.borrow()).call(LvalueRef::bind(
                    (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
                ))
            } {
                return false;
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    return true;
}
pub fn heap_rise_18(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<Vec<i8>>,
    comp: std_less_std_basic_string_char__,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<std_less_std_basic_string_char__> = Rc::new(RefCell::new(comp));
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            std_less_std_basic_string_char__::operator_call(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        match (
            {
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
            {
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
        ) {
            (__tmp_40, __tmp_41) => {
                __tmp_40.write(__tmp_41.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        };
        hole = parent;
    }
    match ({
        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
        Subscripting::subscripting(
            ((first).clone()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    },)
    {
        (__tmp_42,) => {
            __tmp_42.write(value.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        }
    };
}
pub fn heap_rise_19(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<P>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            comp.call(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind((value).clone()),
            )
        }) {
            break;
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        hole = parent;
    }
    {
        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
        Subscripting::subscripting(
            ((first).clone()).bind_lvalue_const(),
            __n.as_pointer().bind_lvalue_const(),
        )
        .as_pointer()
    }
    .write({ *value.upgrade().deref() });
}
pub fn heap_rise_20(
    first: ParameterObject<RandomAccessIterator<bool>>,
    mut hole: i64,
    mut top: i64,
    value: LvalueRef<bool>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    'loop_: while hole > top {
        let mut parent: i64 = (hole - 1_i64) / 2_i64;
        if !({
            (({
                let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .read()) as i32
        } < { (value.read()) as i32 })
        {
            break;
        }
        {
            temporary!(__tmp_44: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_46: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_44 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
                temporary!(
                    __tmp_46 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(parent as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
            ) {
                (__tmp_43, __tmp_45) => {
                    (*__tmp_43.upgrade().deref()).write((*__tmp_45.upgrade().deref()).read());
                    { (*__tmp_43.upgrade().deref()).clone() }
                }
            }
        };
        hole = parent;
    }
    {
        temporary!(__tmp_48: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        match (temporary!(
            __tmp_48 = Rc::new(RefCell::new({
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }))
        ),)
        {
            (__tmp_47,) => {
                (*__tmp_47.upgrade().deref()).write(value.read());
                { (*__tmp_47.upgrade().deref()).clone() }
            }
        }
    };
}
pub fn heap_adjust_21(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<Vec<i8>>,
    comp: std_less_std_basic_string_char__,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let comp: Value<std_less_std_basic_string_char__> = Rc::new(RefCell::new(comp));
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            std_less_std_basic_string_char__::operator_call(
                LvalueRef::bind(comp.as_pointer()),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        match (
            {
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
            {
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
        ) {
            (__tmp_49, __tmp_50) => {
                __tmp_49.write(__tmp_50.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        };
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        match (
            {
                let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
            {
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
        ) {
            (__tmp_51, __tmp_52) => {
                __tmp_51.write(__tmp_52.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        };
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_53: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_53,
                Constructor::construct(
                    __tmp_53.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_18(
                ParameterObject::bind(__tmp_53.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
                { *comp.borrow() },
            )
        }
    };
}
pub fn heap_adjust_22(
    first: ParameterObject<RandomAccessIterator<P>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<P>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            comp.call(
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
                LvalueRef::bind({
                    let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }),
            )
        } {
            child.prefix_dec();
        }
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        {
            let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_54: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_54,
                Constructor::construct(
                    __tmp_54.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_19(
                ParameterObject::bind(__tmp_54.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
                (comp).clone(),
            )
        }
    };
}
pub fn heap_adjust_23(
    first: ParameterObject<RandomAccessIterator<bool>>,
    mut hole: i64,
    mut n: i64,
    value: LvalueRef<bool>,
) {
    let first = first.as_pointer();
    let value = value.as_pointer();
    let mut top: i64 = hole;
    let mut child: i64 = (2_i64 * hole) + 2_i64;
    'loop_: while child < n {
        if {
            temporary!(__tmp_55: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_56: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_55 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                );
                _Bit_reference_operator_Less_24(
                    LvalueRef::bind(temporary!(
                        __tmp_56 = Rc::new(RefCell::new({
                            let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                            Subscripting::subscripting(
                                ((first).clone()).bind_lvalue_const(),
                                __n.as_pointer().bind_lvalue_const(),
                            )
                            .as_pointer()
                        }))
                    )),
                    LvalueRef::bind(__tmp_55.as_pointer()),
                )
            }
        } {
            child.prefix_dec();
        }
        {
            temporary!(__tmp_58: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_60: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_58 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
                temporary!(
                    __tmp_60 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(child as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
            ) {
                (__tmp_57, __tmp_59) => {
                    (*__tmp_57.upgrade().deref()).write((*__tmp_59.upgrade().deref()).read());
                    { (*__tmp_57.upgrade().deref()).clone() }
                }
            }
        };
        hole = child;
        child = (2_i64 * hole) + 2_i64;
    }
    if child == n {
        {
            temporary!(__tmp_62: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_64: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_62 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(hole as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
                temporary!(
                    __tmp_64 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new((child - 1_i64) as isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
            ) {
                (__tmp_61, __tmp_63) => {
                    (*__tmp_61.upgrade().deref()).write((*__tmp_63.upgrade().deref()).read());
                    { (*__tmp_61.upgrade().deref()).clone() }
                }
            }
        };
        hole = child - 1_i64;
    }
    {
        temporary!(__tmp_65: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_65,
                Constructor::construct(
                    __tmp_65.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            heap_rise_20(
                ParameterObject::bind(__tmp_65.as_pointer()),
                hole,
                top,
                LvalueRef::bind((value).clone()),
            )
        }
    };
}
pub fn push_heap_0(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut comp: std_less_std_basic_string_char__,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<Vec<i8>> = Rc::new(RefCell::new(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        ));
        let _dtor_value = DestroyGuard::new(&value);
        {
            temporary!(__tmp_66: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_66,
                    Constructor::construct(
                        __tmp_66.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_18(
                    ParameterObject::bind(__tmp_66.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn push_heap_5(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<P> = Rc::new(RefCell::new(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref(),
        ));
        {
            temporary!(__tmp_67: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_67,
                    Constructor::construct(
                        __tmp_67.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_rise_19(
                    ParameterObject::bind(__tmp_67.as_pointer()),
                    (n - 1_isize) as i64,
                    (n - n) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    (comp).clone(),
                )
            }
        };
    }
}
pub fn pop_heap_1(
    first: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    last: ParameterObject<RandomAccessIterator<Vec<i8>>>,
    mut comp: std_less_std_basic_string_char__,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<Vec<i8>> = Rc::new(RefCell::new(
            {
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .with_mut(|__v: &mut Vec<i8>| __v.take_chars()),
        ));
        let _dtor_value = DestroyGuard::new(&value);
        match (
            {
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
            {
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            },
        ) {
            (__tmp_68, __tmp_69) => {
                __tmp_68.write(__tmp_69.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
            }
        };
        {
            temporary!(__tmp_70: Value<RandomAccessIterator<Vec<i8>> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_70,
                    Constructor::construct(
                        __tmp_70.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_21(
                    ParameterObject::bind(__tmp_70.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    comp,
                )
            }
        };
    }
}
pub fn pop_heap_4(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<P> = Rc::new(RefCell::new(
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref(),
        ));
        {
            let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
            Subscripting::subscripting(
                ((first).clone()).bind_lvalue_const(),
                __n.as_pointer().bind_lvalue_const(),
            )
            .as_pointer()
        }
        .write({
            *{
                let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            }
            .upgrade()
            .deref()
        });
        {
            temporary!(__tmp_71: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_71,
                    Constructor::construct(
                        __tmp_71.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_22(
                    ParameterObject::bind(__tmp_71.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                    (comp).clone(),
                )
            }
        };
    }
}
pub fn pop_heap_25(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    if n > 1_isize {
        let value: Value<bool> = Rc::new(RefCell::new(
            ({
                let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                Subscripting::subscripting(
                    ((first).clone()).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
                .as_pointer()
            })
            .read(),
        ));
        {
            temporary!(__tmp_73: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            temporary!(__tmp_75: Value<Ptr<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            match (
                temporary!(
                    __tmp_73 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(n - 1_isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
                temporary!(
                    __tmp_75 = Rc::new(RefCell::new({
                        let __n: Value<isize> = Rc::new(RefCell::new(0_isize));
                        Subscripting::subscripting(
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                        .as_pointer()
                    }))
                ),
            ) {
                (__tmp_72, __tmp_74) => {
                    (*__tmp_72.upgrade().deref()).write((*__tmp_74.upgrade().deref()).read());
                    { (*__tmp_72.upgrade().deref()).clone() }
                }
            }
        };
        {
            temporary!(__tmp_76: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                temporary!(
                    __tmp_76,
                    Constructor::construct(
                        __tmp_76.as_pointer(),
                        (((first).clone()).bind_lvalue_const(),)
                    )
                );
                heap_adjust_23(
                    ParameterObject::bind(__tmp_76.as_pointer()),
                    (n - n) as i64,
                    (n - 1_isize) as i64,
                    LvalueRef::bind(value.as_pointer()),
                )
            }
        };
    }
}
pub fn make_heap_3(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            let value: Value<P> = Rc::new(RefCell::new(
                *{
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                }
                .upgrade()
                .deref(),
            ));
            {
                temporary!(__tmp_77: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_77,
                        Constructor::construct(
                            __tmp_77.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_22(
                        ParameterObject::bind(__tmp_77.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                        (comp).clone(),
                    )
                }
            };
        }
    }
}
pub fn make_heap_11(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let mut n: isize = {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    };
    {
        let mut i: isize = n / 2_isize;
        'loop_: while i > 0_isize {
            i.prefix_dec();
            let value: Value<bool> = Rc::new(RefCell::new(
                ({
                    let __n: Value<isize> = Rc::new(RefCell::new(i));
                    Subscripting::subscripting(
                        ((first).clone()).bind_lvalue_const(),
                        __n.as_pointer().bind_lvalue_const(),
                    )
                    .as_pointer()
                })
                .read(),
            ));
            {
                temporary!(__tmp_78: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_78,
                        Constructor::construct(
                            __tmp_78.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    heap_adjust_23(
                        ParameterObject::bind(__tmp_78.as_pointer()),
                        i as i64,
                        n as i64,
                        LvalueRef::bind(value.as_pointer()),
                    )
                }
            };
        }
    }
}
pub fn sort_heap_6(
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize
    {
        'for_body: {
            {
                temporary!(__tmp_79: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_80: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_79,
                        Constructor::construct(
                            __tmp_79.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_80,
                        Constructor::construct(
                            __tmp_80.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_4(
                        ParameterObject::bind(__tmp_79.as_pointer()),
                        ParameterObject::bind(__tmp_80.as_pointer()),
                        (comp).clone(),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn sort_heap_12(
    first: ParameterObject<RandomAccessIterator<bool>>,
    last: ParameterObject<RandomAccessIterator<bool>>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while {
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    } > 1_isize
    {
        'for_body: {
            {
                temporary!(__tmp_81: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_82: Value<RandomAccessIterator<bool> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(
                        __tmp_81,
                        Constructor::construct(
                            __tmp_81.as_pointer(),
                            (((first).clone()).bind_lvalue_const(),)
                        )
                    );
                    temporary!(
                        __tmp_82,
                        Constructor::construct(
                            __tmp_82.as_pointer(),
                            (((last).clone()).bind_lvalue_const(),)
                        )
                    );
                    pop_heap_25(
                        ParameterObject::bind(__tmp_81.as_pointer()),
                        ParameterObject::bind(__tmp_82.as_pointer()),
                    )
                }
            };
        }
        PrefixDecrement::prefix_decrement(((last).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn partial_sort_7(
    first: ParameterObject<RandomAccessIterator<P>>,
    middle: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let middle = middle.as_pointer();
    let last = last.as_pointer();
    {
        temporary!(__tmp_83: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_84: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_83,
                Constructor::construct(
                    __tmp_83.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_84,
                Constructor::construct(
                    __tmp_84.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            make_heap_3(
                ParameterObject::bind(__tmp_83.as_pointer()),
                ParameterObject::bind(__tmp_84.as_pointer()),
                (comp).clone(),
            )
        }
    };
    {
        object!(it, RandomAccessIterator<P>, |it| Constructor::construct(
            it.clone(),
            (((middle).clone()).bind_lvalue_const(),)
        ));
        'loop_: while NotEqualComparable::is_not_equal(
            (it.as_pointer()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            'for_body: {
                if {
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    let value: Value<P> = Rc::new(RefCell::new(
                        *(Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                            .as_pointer()
                            .upgrade()
                            .deref(),
                    ));
                    (Indirection::indirection((it.as_pointer()).bind_lvalue_const()))
                        .as_pointer()
                        .write({
                            *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer()
                                .upgrade()
                                .deref()
                        });
                    {
                        temporary!(__tmp_85: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                        {
                            temporary!(
                                __tmp_85,
                                Constructor::construct(
                                    __tmp_85.as_pointer(),
                                    (((first).clone()).bind_lvalue_const(),)
                                )
                            );
                            heap_adjust_22(
                                ParameterObject::bind(__tmp_85.as_pointer()),
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((middle).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                ({
                                    let __r: Value<isize> = Rc::new(RefCell::new(0));
                                    Subtraction::subtraction(
                                        __r.as_pointer(),
                                        ((middle).clone()).bind_lvalue_const(),
                                        ((first).clone()).bind_lvalue_const(),
                                    );
                                    __r.as_pointer().read()
                                }) as i64,
                                LvalueRef::bind(value.as_pointer()),
                                (comp).clone(),
                            )
                        }
                    };
                }
            }
            PrefixIncrement::prefix_increment((it.as_pointer()).bind_lvalue()).as_pointer();
        }
    }
    {
        temporary!(__tmp_86: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_87: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_86,
                Constructor::construct(
                    __tmp_86.as_pointer(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_87,
                Constructor::construct(
                    __tmp_87.as_pointer(),
                    (((middle).clone()).bind_lvalue_const(),)
                )
            );
            sort_heap_6(
                ParameterObject::bind(__tmp_86.as_pointer()),
                ParameterObject::bind(__tmp_87.as_pointer()),
                (comp).clone(),
            )
        }
    };
}
pub fn partial_sort_copy_8(
    __return: Ptr<RandomAccessIterator<P>>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    out: ParameterObject<RandomAccessIterator<P>>,
    out_last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let out = out.as_pointer();
    let out_last = out_last.as_pointer();
    object!(middle, RandomAccessIterator<P>, |middle| {
        Constructor::construct(middle.clone(), (((out).clone()).bind_lvalue_const(),))
    });
    'loop_: while (NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    )) && (NotEqualComparable::is_not_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out_last).clone()).bind_lvalue_const(),
    )) {
        'for_body: {
            (Indirection::indirection((middle.as_pointer()).bind_lvalue_const()))
                .as_pointer()
                .write({
                    *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .upgrade()
                        .deref()
                });
            PrefixIncrement::prefix_increment((middle.as_pointer()).bind_lvalue()).as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    if Cpp17EqualityComparable::is_equal(
        (middle.as_pointer()).bind_lvalue_const(),
        ((out).clone()).bind_lvalue_const(),
    ) {
        Constructor::construct(__return.clone(), ((middle.as_pointer()).bind_rvalue(),));
        return;
    };
    {
        temporary!(__tmp_88: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_89: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_88,
                Constructor::construct(
                    __tmp_88.as_pointer(),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_89,
                Constructor::construct(
                    __tmp_89.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            make_heap_3(
                ParameterObject::bind(__tmp_88.as_pointer()),
                ParameterObject::bind(__tmp_89.as_pointer()),
                (comp).clone(),
            )
        }
    };
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            if {
                comp.call(
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection(((out).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            } {
                let value: Value<P> = Rc::new(RefCell::new(
                    *(Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .upgrade()
                        .deref(),
                ));
                {
                    temporary!(__tmp_90: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                    {
                        temporary!(
                            __tmp_90,
                            Constructor::construct(
                                __tmp_90.as_pointer(),
                                (((out).clone()).bind_lvalue_const(),)
                            )
                        );
                        heap_adjust_22(
                            ParameterObject::bind(__tmp_90.as_pointer()),
                            ({
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }) as i64,
                            ({
                                let __r: Value<isize> = Rc::new(RefCell::new(0));
                                Subtraction::subtraction(
                                    __r.as_pointer(),
                                    (middle.as_pointer()).bind_lvalue_const(),
                                    ((out).clone()).bind_lvalue_const(),
                                );
                                __r.as_pointer().read()
                            }) as i64,
                            LvalueRef::bind(value.as_pointer()),
                            (comp).clone(),
                        )
                    }
                };
            }
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    {
        temporary!(__tmp_91: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_92: Value<RandomAccessIterator<P> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_91,
                Constructor::construct(
                    __tmp_91.as_pointer(),
                    (((out).clone()).bind_lvalue_const(),)
                )
            );
            temporary!(
                __tmp_92,
                Constructor::construct(
                    __tmp_92.as_pointer(),
                    ((middle.as_pointer()).bind_lvalue_const(),)
                )
            );
            sort_heap_6(
                ParameterObject::bind(__tmp_91.as_pointer()),
                ParameterObject::bind(__tmp_92.as_pointer()),
                (comp).clone(),
            )
        }
    };
    Constructor::construct(__return.clone(), ((middle.as_pointer()).bind_rvalue(),));
    return;
}
pub fn minmax_element_9(
    __return: Ptr<(
        Value<RandomAccessIterator<P>>,
        Value<RandomAccessIterator<P>>,
    )>,
    first: ParameterObject<RandomAccessIterator<P>>,
    last: ParameterObject<RandomAccessIterator<P>>,
    mut comp: FnPtr<fn(LvalueRef<Const<P>>, LvalueRef<Const<P>>) -> bool>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    object!(low, RandomAccessIterator<P>, |low| Constructor::construct(
        low.clone(),
        (((first).clone()).bind_lvalue_const(),)
    ));
    object!(
        high,
        RandomAccessIterator<P>,
        |high| Constructor::construct(high.clone(), (((first).clone()).bind_lvalue_const(),))
    );
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        __return.write((
            Rc::new(RefCell::new({ (*low.borrow()).clone() })),
            Rc::new(RefCell::new({ (*high.borrow()).clone() })),
        ));
        return;
    }
    if {
        comp.call(
            LvalueRef::bind(
                (Indirection::indirection(((first).clone()).bind_lvalue_const())).as_pointer(),
            ),
            LvalueRef::bind(
                (Indirection::indirection((low.as_pointer()).bind_lvalue_const())).as_pointer(),
            ),
        )
    } {
        CopyAssignable::copy_assign(
            (low.as_pointer()).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    } else {
        CopyAssignable::copy_assign(
            (high.as_pointer()).bind_lvalue(),
            ((first).clone()).bind_lvalue_const(),
        )
        .as_pointer();
    }
    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            object!(
                next,
                RandomAccessIterator<P>,
                |next| Constructor::construct(
                    next.clone(),
                    (((first).clone()).bind_lvalue_const(),)
                )
            );
            PrefixIncrement::prefix_increment((next.as_pointer()).bind_lvalue()).as_pointer();
            if Cpp17EqualityComparable::is_equal(
                (next.as_pointer()).bind_lvalue_const(),
                ((last).clone()).bind_lvalue_const(),
            ) {
                if {
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                } else if !({
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                break 'loop_;
            }
            if {
                comp.call(
                    LvalueRef::bind(
                        (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                    LvalueRef::bind(
                        (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                            .as_pointer(),
                    ),
                )
            } {
                if {
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !({
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            } else {
                if {
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((low.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                } {
                    CopyAssignable::copy_assign(
                        (low.as_pointer()).bind_lvalue(),
                        ((first).clone()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
                if !({
                    comp.call(
                        LvalueRef::bind(
                            (Indirection::indirection((next.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                        LvalueRef::bind(
                            (Indirection::indirection((high.as_pointer()).bind_lvalue_const()))
                                .as_pointer(),
                        ),
                    )
                }) {
                    CopyAssignable::copy_assign(
                        (high.as_pointer()).bind_lvalue(),
                        (next.as_pointer()).bind_lvalue_const(),
                    )
                    .as_pointer();
                }
            }
            CopyAssignable::copy_assign(
                ((first).clone()).bind_lvalue(),
                (next.as_pointer()).bind_lvalue_const(),
            )
            .as_pointer();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
    __return.write((
        Rc::new(RefCell::new({ (*low.borrow()).clone() })),
        Rc::new(RefCell::new({ (*high.borrow()).clone() })),
    ));
    return;
}
pub fn hypot_14(mut x: f64, mut y: f64, mut z: f64) -> f64 {
    let mut a: f64 = (x).abs();
    let mut b: f64 = (y).abs();
    let mut c: f64 = (z).abs();
    let mut scale: f64 = if a < b {
        if b < c { c } else { b }
    } else {
        if a < c { c } else { a }
    };
    if scale == 0_f64 {
        return 0_f64;
    }
    return scale
        * ((((a / scale) * (a / scale)) + ((b / scale) * (b / scale)))
            + ((c / scale) * (c / scale)))
            .sqrt();
}
pub fn hypot_15(mut x: i32, mut y: f32, mut z: i32) -> f64 {
    return { hypot_14(x as f64, y as f64, z as f64) };
}
pub fn allocator_allocate_26(
    self_: LvalueRef<CxxAllocator<P>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<P> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<P> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_27(
    self_: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<Vec<i8>> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<Vec<i8>> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_28(
    self_: LvalueRef<CxxAllocator<bool>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<bool> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<bool> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_29(_a0: LvalueRef<Const<CxxAllocator<P>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(8usize as u64)
        as usize;
}
pub fn allocator_max_size_30(_a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64).wrapping_div(32usize as u64)
        as usize;
}
pub fn allocator_max_size_31(_a0: LvalueRef<Const<CxxAllocator<bool>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<bool>() as u64) as usize;
}
pub fn allocator_construct_32(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: RvalueRef<Vec<i8>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write(args.with_mut(|__v: &mut Vec<i8>| __v.take_chars()));
        __p
    };
}
pub fn allocator_construct_33(
    _a0: LvalueRef<CxxAllocator<Vec<i8>>>,
    mut object: Ptr<Vec<i8>>,
    args: LvalueRef<Const<Vec<i8>>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<Vec<i8>>();
        (__p.clone()).write({ (*args.upgrade().deref()).clone() });
        __p
    };
}
pub fn allocator_construct_34(
    _a0: LvalueRef<CxxAllocator<P>>,
    mut object: Ptr<P>,
    args: RvalueRef<P>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<P>();
        (__p.clone()).write(*args.upgrade().deref());
        __p
    };
}
pub fn allocator_construct_35(_a0: LvalueRef<CxxAllocator<P>>, mut object: Ptr<P>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<P>();
        (__p.clone()).write(<P>::default());
        __p
    };
}
pub fn allocator_construct_36(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: LvalueRef<Const<bool>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_37(
    _a0: LvalueRef<CxxAllocator<bool>>,
    mut object: Ptr<bool>,
    args: RvalueRef<bool>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<bool>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_destroy_38(_a0: LvalueRef<CxxAllocator<P>>, mut object: Ptr<P>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_39(_a0: LvalueRef<CxxAllocator<Vec<i8>>>, mut object: Ptr<Vec<i8>>) {
    let _a0 = _a0.as_pointer();
    Destructible::destroy(ReferenceBinding::bind_lvalue((object).clone()));
}
pub fn allocator_destroy_40(_a0: LvalueRef<CxxAllocator<bool>>, mut object: Ptr<bool>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_41(
    _a0: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
    _a1: LvalueRef<Const<CxxAllocator<Vec<i8>>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
pub fn _Bit_reference_operator_Less_24(
    self_: LvalueRef<Const<Ptr<bool>>>,
    other: LvalueRef<Const<Ptr<bool>>>,
) -> bool {
    let self_ = self_.const_cast();
    let other = other.const_cast();
    return (!((*self_.upgrade().deref()).read())) && ((*other.upgrade().deref()).read());
}
impl Constructor<(RvalueRef<Self>,)> for P {
    fn construct(__return: Ptr<Self>, __args: (RvalueRef<Self>,)) {
        let (args,) = __args;
        let args = args.as_pointer();
        __return.write(args.read());
    }
}
impl Constructor<()> for P {
    fn construct(__return: Ptr<Self>, __args: ()) {
        let () = __args;
        __return.write(<Self>::default());
    }
}
pub fn __cpp2rust_init_globals() {
    let _ = value_17.with(|_| ());
}
