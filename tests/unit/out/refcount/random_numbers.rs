extern crate libcc2rs;
use libcc2rs::*;
use std::cell::RefCell;
use std::collections::BTreeMap;
use std::io::prelude::*;
use std::io::{Read, Seek, Write};
use std::os::fd::AsFd;
use std::rc::{Rc, Weak};
pub fn __random_below_0(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut product : u128 = (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
    let mut low: u64 = product as u64;
    if low < range {
        let mut threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while low < threshold {
            product = (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return (product >> (64 as i32)) as u64;
}
pub fn __random_below_1(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u32,
) -> u32 {
    let g = g.as_pointer();
    let mut product : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
    let mut low: u32 = product as u32;
    if low < range {
        let mut threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while low < threshold {
            product = (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return (product >> (32 as i32)) as u32;
}
pub fn __random_below_2(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut product : u128 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
    let mut low: u64 = product as u64;
    if low < range {
        let mut threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while low < threshold {
            product = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64 ) as u128   ) . wrapping_mul (   range as u128   ) ;
            low = product as u64;
        }
    }
    return (product >> (64 as i32)) as u64;
}
pub fn __random_below_3(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u32,
) -> u32 {
    let g = g.as_pointer();
    let mut product : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
    let mut low: u32 = product as u32;
    if low < range {
        let mut threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while low < threshold {
            product = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u32 ) as u64   ) . wrapping_mul (   range as u64   ) ;
            low = product as u32;
        }
    }
    return (product >> (32 as i32)) as u32;
}
pub fn __random_below_4(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut product: u128 = ((({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    }) as u64) as u128)
        .wrapping_mul(range as u128);
    let mut low: u64 = product as u64;
    if low < range {
        let mut threshold: u64 = ((range).wrapping_neg() as u64).wrapping_rem(range);
        'loop_: while low < threshold {
            product = ((({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            }) as u64) as u128)
                .wrapping_mul(range as u128);
            low = product as u64;
        }
    }
    return (product >> (64 as i32)) as u64;
}
pub fn __random_below_5(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u32,
) -> u32 {
    let g = g.as_pointer();
    let mut product: u64 = ((({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    }) as u32) as u64)
        .wrapping_mul(range as u64);
    let mut low: u32 = product as u32;
    if low < range {
        let mut threshold: u32 = ((range).wrapping_neg() as u32).wrapping_rem(range);
        'loop_: while low < threshold {
            product = ((({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            }) as u32) as u64)
                .wrapping_mul(range as u64);
            low = product as u32;
        }
    }
    return (product >> (32 as i32)) as u32;
}
pub fn __random_up_to_6(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } ) as u64 ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64 ) as u64   ) ;
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {}
        {
            return ({ __random_below_1(LvalueRef::bind((g).clone()), n as u32) }) as u64;
        }
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64 ) as u64   ) ;
        'loop_: while result >= end {
            result = (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_6(LvalueRef::bind((g).clone()), (range).wrapping_div(n))
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64 ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64 ) as u64   ) ;
}
pub fn __random_up_to_7(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated : u64 = (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } ) as u64   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   ) ;
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {}
        {
            return ({ __random_below_1(LvalueRef::bind((g).clone()), n as u32) }) as u64;
        }
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   ) ;
        'loop_: while result >= end {
            result = (   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_7(LvalueRef::bind((g).clone()), (range).wrapping_div(n))
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   ) ;
}
pub fn __random_up_to_8(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as u64 ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {
            return ({ __random_below_2(LvalueRef::bind((g).clone()), n as u64) }) as u64;
        }
        {}
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
        'loop_: while result >= end {
            result = (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_8(
                    LvalueRef::bind((g).clone()),
                    (range).wrapping_div(::std::hint::black_box(n)),
                )
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
}
pub fn __random_up_to_9(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated : u64 = (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as u64   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   ) ;
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {
            return { __random_below_2(LvalueRef::bind((g).clone()), n) };
        }
        {}
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result : u64 = (   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   ) ;
        'loop_: while result >= end {
            result = (   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   ) ;
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_9(
                    LvalueRef::bind((g).clone()),
                    (range).wrapping_div(::std::hint::black_box(n)),
                )
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   ) ;
}
pub fn __random_up_to_10(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated: u64 =
        ((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() }) as u64)
            as u64)
            .wrapping_sub(
                (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64) as u64,
            );
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {}
        {}
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result: u64 = (({
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind((g).clone()),
            )
        }) as u64)
            .wrapping_sub(
                (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64) as u64,
            );
        'loop_: while result >= end {
            result = (({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            }) as u64)
                .wrapping_sub(
                    (({
                        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min()
                    }) as u64) as u64,
                );
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_10(LvalueRef::bind((g).clone()), (range).wrapping_div(n))
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) } ) as u64   ) . wrapping_sub (   ( ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) } ) as u64 ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return (({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    }) as u64)
        .wrapping_sub(
            (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                as u64) as u64,
        );
}
pub fn __random_up_to_11(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    mut range: u64,
) -> u64 {
    let g = g.as_pointer();
    let mut generated: u64 =
        (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() }) as u64)
            .wrapping_sub(
                ({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64,
            );
    if generated > range {
        let mut n: u64 = (range).wrapping_add(1_u64);
        {}
        {}
        let mut scale: u64 = (generated).wrapping_div(n);
        let mut end: u64 = (n).wrapping_mul(scale);
        let mut result: u64 = ({
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind((g).clone()),
            )
        })
        .wrapping_sub(
            ({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() }) as u64,
        );
        'loop_: while result >= end {
            result = ({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((g).clone()),
                )
            })
            .wrapping_sub(
                ({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64,
            );
        }
        return (result).wrapping_div(scale);
    }
    if generated < range {
        let mut n: u64 = (generated).wrapping_add(1_u64);
        'loop_: while true {
            let mut high: u64 = (n).wrapping_mul({
                __random_up_to_11(LvalueRef::bind((g).clone()), (range).wrapping_div(n))
            });
            let mut result : u64 = ( high ) . wrapping_add (   (   { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) } ) as u64   )   ) ;
            if (result <= range) && (result >= high) {
                return result;
            }
        }
    }
    return ({
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
            LvalueRef::bind((g).clone()),
        )
    })
    .wrapping_sub(
        ({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() }) as u64,
    );
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_uniform_int_distribution___param_type {
    #[offset(0)]
    a_: i32,
    #[offset(4)]
    b_: i32,
}
impl std_uniform_int_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: i32, mut b: i32) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_uniform_int_distribution_int_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_uniform_int_distribution___param_type,
}
impl std_uniform_int_distribution_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: i32, mut b: i32) {
        std_uniform_int_distribution___param_type::constructor_2(field_ptr!(this, param_), a, b);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 =
            (({ std_uniform_int_distribution___param_type::b(LvalueRef::bind((param).clone())) })
                as u64)
                .wrapping_sub(
                    ({
                        std_uniform_int_distribution___param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }) as u64,
                );
        return (({ __random_up_to_8(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({ std_uniform_int_distribution___param_type::a(LvalueRef::bind((param).clone())) })
                as u64,
        )) as i32;
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 =
            (({ std_uniform_int_distribution___param_type::b(LvalueRef::bind((param).clone())) })
                as u64)
                .wrapping_sub(
                    ({
                        std_uniform_int_distribution___param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }) as u64,
                );
        return (({ __random_up_to_10(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({ std_uniform_int_distribution___param_type::a(LvalueRef::bind((param).clone())) })
                as u64,
        )) as i32;
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 =
            (({ std_uniform_int_distribution___param_type::b(LvalueRef::bind((param).clone())) })
                as u64)
                .wrapping_sub(
                    ({
                        std_uniform_int_distribution___param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }) as u64,
                );
        return (({ __random_up_to_6(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({ std_uniform_int_distribution___param_type::a(LvalueRef::bind((param).clone())) })
                as u64,
        )) as i32;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_uniform_int_distribution_unsigned_short__param_type {
    #[offset(0)]
    a_: u16,
    #[offset(2)]
    b_: u16,
}
impl std_uniform_int_distribution_unsigned_short__param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: u16, mut b: u16) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> u16 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> u16 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_uniform_int_distribution_unsigned_short_ {
    #[offset(0)]
    #[byte_size(4)]
    param_: std_uniform_int_distribution_unsigned_short__param_type,
}
impl std_uniform_int_distribution_unsigned_short_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: u16, mut b: u16) {
        std_uniform_int_distribution_unsigned_short__param_type::constructor_2(
            field_ptr!(this, param_),
            a,
            b,
        );
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> u16 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_unsigned_short_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> u16 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_unsigned_short_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> u16 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_unsigned_short_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_short__param_type>>,
    ) -> u16 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_unsigned_short__param_type::b(LvalueRef::bind(
                (param).clone(),
            ))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return (({ __random_up_to_6(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        )) as u16;
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_short__param_type>>,
    ) -> u16 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_unsigned_short__param_type::b(LvalueRef::bind(
                (param).clone(),
            ))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return (({ __random_up_to_8(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        )) as u16;
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_short__param_type>>,
    ) -> u16 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_unsigned_short__param_type::b(LvalueRef::bind(
                (param).clone(),
            ))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return (({ __random_up_to_10(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_unsigned_short__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        )) as u16;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_uniform_int_distribution_long_long__param_type {
    #[offset(0)]
    a_: i64,
    #[offset(8)]
    b_: i64,
}
impl std_uniform_int_distribution_long_long__param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: i64, mut b: i64) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> i64 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_uniform_int_distribution_long_long_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_uniform_int_distribution_long_long__param_type,
}
impl std_uniform_int_distribution_long_long_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: i64, mut b: i64) {
        std_uniform_int_distribution_long_long__param_type::constructor_2(
            field_ptr!(this, param_),
            a,
            b,
        );
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_long_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_long_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_long_long_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_long_long__param_type>>,
    ) -> i64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_long_long__param_type::b(LvalueRef::bind((param).clone()))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return (({ __random_up_to_7(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        )) as i64;
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_long_long__param_type>>,
    ) -> i64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_long_long__param_type::b(LvalueRef::bind((param).clone()))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return (({ __random_up_to_9(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        )) as i64;
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution_long_long__param_type>>,
    ) -> i64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_long_long__param_type::b(LvalueRef::bind((param).clone()))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return (({ __random_up_to_11(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_long_long__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        )) as i64;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_uniform_int_distribution_unsigned_long__param_type {
    #[offset(0)]
    a_: u64,
    #[offset(8)]
    b_: u64,
}
impl std_uniform_int_distribution_unsigned_long__param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: u64, mut b: u64) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> u64 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_uniform_int_distribution_unsigned_long_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_uniform_int_distribution_unsigned_long__param_type,
}
impl std_uniform_int_distribution_unsigned_long_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_uniform_int_distribution_unsigned_long_::constructor_2(this.clone(), 0_u64, <u64>::MAX);
    }
    pub fn constructor_2(this: Ptr<Self>, mut a: u64, mut b: u64) {
        std_uniform_int_distribution_unsigned_long__param_type::constructor_2(
            field_ptr!(this, param_),
            a,
            b,
        );
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> u64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_unsigned_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> u64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_unsigned_long_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> u64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_int_distribution_unsigned_long_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_long__param_type>>,
    ) -> u64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_unsigned_long__param_type::b(LvalueRef::bind(
                (param).clone(),
            ))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return ({ __random_up_to_6(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        ) as u64;
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_long__param_type>>,
    ) -> u64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_unsigned_long__param_type::b(LvalueRef::bind(
                (param).clone(),
            ))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return ({ __random_up_to_8(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        ) as u64;
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_int_distribution_unsigned_long__param_type>>,
    ) -> u64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut range: u64 = (({
            std_uniform_int_distribution_unsigned_long__param_type::b(LvalueRef::bind(
                (param).clone(),
            ))
        }) as u64)
            .wrapping_sub(
                ({
                    std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                        (param).clone(),
                    ))
                }) as u64,
            );
        return ({ __random_up_to_10(LvalueRef::bind((g).clone()), range) }).wrapping_add(
            ({
                std_uniform_int_distribution_unsigned_long__param_type::a(LvalueRef::bind(
                    (param).clone(),
                ))
            }) as u64,
        ) as u64;
    }
}
pub fn __invoke_12(
    f: LvalueRef<std_uniform_int_distribution_int_>,
    args: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> i32 {
    let f = f.as_pointer();
    let args = args.as_pointer();
    {
        return {
            std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((f ).clone()) , LvalueRef ::bind ( (args ).clone() ) , )
        };
    }
    panic!("ub: non-void function does not return a value")
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_allocator_arg_t {}
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub  fn constructor_2_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , first: RvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >, ) { let first = first.as_pointer(); field!(this, __base).write(<std___cpp2rust_tuple_elements_1_ >::default() ); field!(this, element).write(( *first.upgrade().deref()  ).clone() ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_tuple_elements_1_ , #[offset(0)] #[byte_size(8)] pub element : Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> , }
impl std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub  fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, element).write({ (*_a0.upgrade().deref()) . element .clone() } ); } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(1)]
pub struct std___cpp2rust_tuple_elements_1_ {}
impl std___cpp2rust_tuple_elements_1_ {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
}
impl Default for std___cpp2rust_tuple_elements_1_ {
    fn default() -> Self {
        { std___cpp2rust_tuple_elements_1_ {} }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_elements_tag {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_indices_0_ {}pub fn __cpp2rust_element_13 ( elements: LvalueRef<std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) -> LvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >{
    let elements = elements.as_pointer();
    return LvalueRef::bind(field_ptr!(elements, element));
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_convert_tag {}
impl std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub  fn constructor_3_1(this: Ptr<Self>, values: RvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >, ) { let values = values.as_pointer(); std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_2_1(field_ptr!(this, __elements), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((values ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____unusable
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, TriviallyDestructible)]
#[byte_size(8)]
pub struct std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { #[offset(0)] #[byte_size(8)] pub __elements : std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ , }
impl std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub  fn constructor_5(this: Ptr<Self>, _a0: RvalueRef<std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) { let _a0 = _a0.as_pointer(); std___cpp2rust_tuple_elements_0__std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_7(field_ptr!(this, __elements), RvalueRef::bind(field_ptr!(_a0 , __elements) )) ;
} }pub fn get_14 ( t: LvalueRef<std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) -> LvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >{
    let t = t.as_pointer();
    return LvalueRef::bind(
        ({ __cpp2rust_element_13(LvalueRef::bind(field_ptr!(t, __elements))) }).as_pointer(),
    );
}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub  fn constructor_1_1(this: Ptr<Self>, mut _a0: std___cpp2rust_elements_tag , f: RvalueRef<std_uniform_int_distribution_int_ >, bound: RvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >, ) { let f = f.as_pointer(); let bound = bound.as_pointer(); field!(this, __base).write(<std___cpp2rust_bind_result_std___cpp2rust_deduced__std_uniform_int_distribution_int___void_ >::default() ); field!(this, f_).write( *f.upgrade().deref()  ); std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_3_1(field_ptr!(this, bound_), RvalueRef::bind((bound ).clone() )) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(
    Clone, CppRecord, VaArg, Destructible, TriviallyDestructible, CopyAssignable, MoveAssignable,
)]
#[byte_size(16)]
pub struct std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { #[offset(0)] #[byte_size(1)] pub __base : std___cpp2rust_bind_result_std___cpp2rust_deduced__std_uniform_int_distribution_int___void_ , #[offset(0)] #[byte_size(8)] f_ : std_uniform_int_distribution_int_ , #[offset(8)] #[byte_size(8)] bound_ : std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ , }
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { pub  fn constructor_4(this: Ptr<Self>, _a0: RvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, ) { let _a0 = _a0.as_pointer(); field!(this, __base).write({ (*_a0.upgrade().deref()) . __base  } ); field!(this, f_).write({ (*_a0.upgrade().deref()) . f_  } ); std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_5(field_ptr!(this, bound_), RvalueRef::bind(field_ptr!(_a0 , bound_) )) ;
} pub fn operator_call_2 ( this: LvalueRef<Self> , ) -> i32 { let this = this.as_pointer(); return   { std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::__call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_uniform_int_distribution____class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253______0 ( LvalueRef ::bind ( (this ).clone() ) , <std___cpp2rust_indices_0_ >::default() , ) }   ;
} fn __call_6_class_std___cpp2rust_bind_struct_std___cpp2rust_deduced__class_std_uniform_int_distribution____class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253______0 ( self_: LvalueRef<std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ >, mut _a1 : std___cpp2rust_indices_0_ , ) -> i32 { let self_ = self_.as_pointer(); let bound : Ptr< std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ > = field_ptr!(self_ , bound_) ;
;
;
{ return   { __invoke_12 ( LvalueRef ::bind ( field_ptr!(self_ , f_) ) , LvalueRef ::bind ( (  { std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____void_::get_1_class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ ( LvalueRef ::bind ( (  { get_14 ( LvalueRef ::bind ( (bound ).clone() ) , ) }   ).as_pointer() ) , ) }   ).as_pointer() ) , ) }   ;
} panic!("ub: non-void function does not return a value") } }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_const_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_volatile_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____result_const_volatile_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___
{}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____void_
{}
impl std___cpp2rust_bound_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253____void_ { pub fn get_1_class_std_reference_wrapper_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ ( bound: LvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >, ) -> LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ > { let bound = bound.as_pointer(); return LvalueRef ::bind (  { (  *bound.upgrade().deref()   ).clone() }  ) ;
} }
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_deduced {}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, Trivial)]
#[byte_size(1)]
pub struct std___cpp2rust_bind_result_std___cpp2rust_deduced__std_uniform_int_distribution_int___void_
{}
impl std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { }pub fn bind_15 ( f: RvalueRef<std_uniform_int_distribution_int_ >, args: RvalueRef<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> >, ) -> std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___{
    let f = f.as_pointer();
    let args = args.as_pointer();
    return {
        let __v: Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ > = Rc::new(RefCell::new(ZeroInitialization::zero_init()));
        std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::constructor_1_1(__v.as_pointer(), <std___cpp2rust_elements_tag >::default() , RvalueRef::bind((f ).clone() ), RvalueRef::bind((args ).clone() )) ;
        Rc::try_unwrap(__v).ok().unwrap().into_inner()
    };
}
impl std_seed_seq {
    pub fn constructor_2_1(this: Ptr<Self>, values: ParameterObject<CxxInitializerList<i32>>) {
        let values = values.as_pointer();
        std_seed_seq::constructor_3_2(this.clone(), { (*values.upgrade().deref()).begin() }, {
            (*values.upgrade().deref()).end()
        });
    }
}
impl std_seed_seq {
    pub fn constructor_3_2(this: Ptr<Self>, mut first: Ptr<i32>, mut last: Ptr<i32>) {
        CxxVector::construct(field_ptr!(this, values_), ());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                CxxVector::push_back(
                    (field_ptr!(this, values_)).bind_lvalue(),
                    (first.read()) as u32,
                );
            }
            first.prefix_inc();
        }
    }
}
#[derive(TypeTraits, CppRecord, Destructible)]
#[byte_size(24)]
pub struct std_seed_seq {
    #[offset(0)]
    #[byte_size(24)]
    values_: CxxVector<u32>,
}
impl std_seed_seq {
    pub fn constructor_1(this: Ptr<Self>) {
        CxxVector::construct(field_ptr!(this, values_), ());
    }
    pub fn size(this: LvalueRef<Const<Self>>) -> usize {
        let this = this.const_cast();
        return ((*this.upgrade().deref()).values_).size();
    }
    pub fn generate_8_class___gnu_cxx___normal_iterator_unsigned_int_ptr__class_std_vector_unsigned_int___(
        this: LvalueRef<Self>,
        first: ParameterObject<RandomAccessIterator<u32>>,
        last: ParameterObject<RandomAccessIterator<u32>>,
    ) {
        let first = first.as_pointer();
        let last = last.as_pointer();
        let this = this.as_pointer();
        if Cpp17EqualityComparable::is_equal(
            ((first).clone()).bind_lvalue_const(),
            ((last).clone()).bind_lvalue_const(),
        ) {
            return;
        }
        let mut n: usize = ({
            let __r: Value<isize> = Rc::new(RefCell::new(0));
            Subtraction::subtraction(
                __r.as_pointer(),
                ((last).clone()).bind_lvalue_const(),
                ((first).clone()).bind_lvalue_const(),
            );
            __r.as_pointer().read()
        }) as usize;
        let mut s: usize = ((*this.upgrade().deref()).values_).size();
        object!(mut x, CxxVector<u32>, |x| CxxVector::construct(
            x,
            (n, 2341178251_u32)
        ));
        let mut t: usize = if n >= 623_usize {
            11_usize
        } else {
            if n >= 68_usize {
                7_usize
            } else {
                if n >= 39_usize {
                    5_usize
                } else {
                    if n >= 7_usize {
                        3_usize
                    } else {
                        ((n).wrapping_sub(1_usize)).wrapping_div(2_usize)
                    }
                }
            }
        };
        let mut p: usize = ((n).wrapping_sub(t)).wrapping_div(2_usize);
        let mut q: usize = (p).wrapping_add(t);
        let mut m: usize = if (s).wrapping_add(1_usize) > n {
            (s).wrapping_add(1_usize)
        } else {
            n
        };
        {
            let mut k: usize = 0_usize;
            'loop_: while k < m {
                'for_body: {
                    let mut old: u32 = (((x).element((k).wrapping_rem(n)).read())
                        ^ ((x).element(((k).wrapping_add(p)).wrapping_rem(n)).read()))
                        ^ ((x)
                            .element((((k).wrapping_add(n)).wrapping_sub(1_usize)).wrapping_rem(n))
                            .read());
                    let mut r1: u32 = (1664525_u32 as u32).wrapping_mul(old ^ (old >> 27));
                    let mut r2: u32 = (r1).wrapping_add(((k).wrapping_rem(n)) as u32);
                    if k == 0_usize {
                        r2 = (r1).wrapping_add(s as u32);
                    } else if k <= s {
                        r2 = {
                            (r2).wrapping_add(
                                ({
                                    ((*this.upgrade().deref()).values_)
                                        .element((k).wrapping_sub(1_usize))
                                })
                                .read(),
                            )
                        };
                    }
                    {
                        match ({ r1 }, {
                            (x).element(((k).wrapping_add(p)).wrapping_rem(n))
                        }) {
                            (__tmp_0, __tmp_1) => __tmp_1.with_mut(|__tmp_1| {
                                (*__tmp_1) = (*__tmp_1).wrapping_add(__tmp_0);
                            }),
                        }
                    };
                    {
                        match ({ r2 }, {
                            (x).element(((k).wrapping_add(q)).wrapping_rem(n))
                        }) {
                            (__tmp_2, __tmp_3) => __tmp_3.with_mut(|__tmp_3| {
                                (*__tmp_3) = (*__tmp_3).wrapping_add(__tmp_2);
                            }),
                        }
                    };
                    let __rhs = r2;
                    (x).element((k).wrapping_rem(n)).write(__rhs);
                }
                k.prefix_inc();
            }
        }
        {
            let mut k: usize = m;
            'loop_: while k < (m).wrapping_add(n) {
                'for_body: {
                    let mut old: u32 = (((x).element((k).wrapping_rem(n)).read())
                        .wrapping_add((x).element(((k).wrapping_add(p)).wrapping_rem(n)).read()))
                    .wrapping_add(
                        (x).element((((k).wrapping_add(n)).wrapping_sub(1_usize)).wrapping_rem(n))
                            .read(),
                    );
                    let mut r3: u32 = (1566083941_u32 as u32).wrapping_mul(old ^ (old >> 27));
                    let mut r4: u32 = (r3).wrapping_sub(((k).wrapping_rem(n)) as u32);
                    let __rhs = r3;
                    {
                        (x).element(((k).wrapping_add(p)).wrapping_rem(n))
                            .with_mut(|__v| *__v = *__v ^ __rhs)
                    };
                    let __rhs = r4;
                    {
                        (x).element(((k).wrapping_add(q)).wrapping_rem(n))
                            .with_mut(|__v| *__v = *__v ^ __rhs)
                    };
                    let __rhs = r4;
                    (x).element((k).wrapping_rem(n)).write(__rhs);
                }
                k.prefix_inc();
            }
        }
        {
            let mut k: usize = 0_usize;
            'loop_: while k < n {
                'for_body: {
                    let __rhs = (x).element(k).read();
                    (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                        .as_pointer()
                        .write(__rhs);
                    PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
                }
                k.prefix_inc();
            }
        }
    }
}
thread_local!(
    pub static default_seed_19: Value<u64> = Rc::new(RefCell::new(1_u64));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ {
    #[offset(0)]
    x_: u64,
}
impl std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ {
    pub fn min() -> u64 {
        return if 0_u64 == 0_u64 { 1 } else { 0 } as u64;
    }
    pub fn max() -> u64 {
        return (2147483647_u64 as u64).wrapping_sub(1_u64);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x_).write(0_u64);
        {
            std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::seed(
                LvalueRef::bind(this.clone()),
                1 as u64,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, x_).write(0_u64);
        {
            std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::seed(
                LvalueRef::bind(this.clone()),
                value,
            )
        };
    }
    pub fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_pointer();
        let __rhs = if (({
            std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::__mod(0_u64)
        }) == 0_u64)
            && (({
                std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::__mod(value)
            }) == 0_u64)
        {
            1_u64
        } else {
            { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::__mod(value) }
        };
        field!(this, x_).write(__rhs);
    }
    pub fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_pointer();
        'loop_: while n != 0_u64 {
            'for_body: {
                std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
                    LvalueRef::bind((this).clone()),
                );
            }
            n.prefix_dec();
        }
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        {
            field!(this, x_).write(
                (((((16807_u64 as u128) as u128).wrapping_mul(field!(this, x_).read() as u128))
                    .wrapping_add(0_u64 as u128))
                .wrapping_rem(
                    (if 2147483647_u64 == 0_u64 {
                        1_u64
                    } else {
                        2147483647_u64
                    }) as u128,
                )) as u64,
            );
        }
        return field!(this, x_).read();
    }
    fn __mod(mut value: u64) -> u64 {
        return if 2147483647_u64 == 0_u64 {
            value
        } else {
            (value).wrapping_rem(
                (if 2147483647_u64 == 0_u64 {
                    1_u64
                } else {
                    2147483647_u64
                }) as u64,
            )
        };
    }
}
thread_local!(
    pub static default_seed_23: Value<u64> = Rc::new(RefCell::new(1_u64));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    #[offset(0)]
    x_: u64,
}
impl std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ {
    pub fn min() -> u64 {
        return if 0_u64 == 0_u64 { 1 } else { 0 } as u64;
    }
    pub fn max() -> u64 {
        return (2147483647_u64 as u64).wrapping_sub(1_u64);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x_).write(0_u64);
        {
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::seed(
                LvalueRef::bind(this.clone()),
                1 as u64,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, x_).write(0_u64);
        {
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::seed(
                LvalueRef::bind(this.clone()),
                value,
            )
        };
    }
    pub fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_pointer();
        let __rhs = if (({
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(0_u64)
        }) == 0_u64)
            && (({
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(value)
            }) == 0_u64)
        {
            1_u64
        } else {
            { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::__mod(value) }
        };
        field!(this, x_).write(__rhs);
    }
    pub fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_pointer();
        'loop_: while n != 0_u64 {
            'for_body: {
                std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                    LvalueRef::bind((this).clone()),
                );
            }
            n.prefix_dec();
        }
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        {
            field!(this, x_).write(
                (((((48271_u64 as u128) as u128).wrapping_mul(field!(this, x_).read() as u128))
                    .wrapping_add(0_u64 as u128))
                .wrapping_rem(
                    (if 2147483647_u64 == 0_u64 {
                        1_u64
                    } else {
                        2147483647_u64
                    }) as u128,
                )) as u64,
            );
        }
        return field!(this, x_).read();
    }
    fn __mod(mut value: u64) -> u64 {
        return if 2147483647_u64 == 0_u64 {
            value
        } else {
            (value).wrapping_rem(
                (if 2147483647_u64 == 0_u64 {
                    1_u64
                } else {
                    2147483647_u64
                }) as u64,
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(4)]
pub struct std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ {
    #[offset(0)]
    x_: u32,
}
impl std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ {
    pub fn constructor_2(this: Ptr<Self>, mut value: u32) {
        field!(this, x_).write(0_u32);
        {
            std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::seed(
                LvalueRef::bind(this.clone()),
                value,
            )
        };
    }
    pub fn seed(this: LvalueRef<Self>, mut value: u32) {
        let this = this.as_pointer();
        let __rhs = if (({
            std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::__mod(0_u32)
        }) == 0_u32)
            && (({
                std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::__mod(value)
            }) == 0_u32)
        {
            1_u32
        } else {
            { std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::__mod(value) }
        };
        field!(this, x_).write(__rhs);
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        {
            field!(this, x_).write(
                (((((40014_u32 as u128) as u128).wrapping_mul(field!(this, x_).read() as u128))
                    .wrapping_add(0_u32 as u128))
                .wrapping_rem(
                    (if 2147483563_u32 == 0_u32 {
                        1_u32
                    } else {
                        2147483563_u32
                    }) as u128,
                )) as u32,
            );
        }
        return field!(this, x_).read();
    }
    fn __mod(mut value: u32) -> u32 {
        return if 2147483563_u32 == 0_u32 {
            value
        } else {
            (value).wrapping_rem(
                (if 2147483563_u32 == 0_u32 {
                    1_u32
                } else {
                    2147483563_u32
                }) as u32,
            )
        };
    }
}
impl std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ { pub  fn constructor_3_1(this: Ptr<Self>, seq: LvalueRef<std_seed_seq >, ) { let seq = seq.as_pointer(); field!(this, x_).write((0..624).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, next_).write(0_usize );   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::seed_7_class_std_seed_seq_void ( LvalueRef::bind(this.clone()) , LvalueRef ::bind ( (seq ).clone() ) , ) }   ;
} }
thread_local!(
    pub static default_seed_41: Value<u64> = Rc::new(RefCell::new(5489_u64));
);
pub fn operator_eq_42(
    a: LvalueRef<Const<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >>,
    b: LvalueRef<Const<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >>,
) -> bool {
    let a = a.const_cast();
    let b = b.const_cast();
    {
        let mut i: usize = 0_usize;
        'loop_: while i < (624_u64 as usize) {
            'for_body: {
                if { array_elem!(a, x_, i).read() } != { array_elem!(b, x_, i).read() } {
                    return false;
                }
            }
            i.prefix_inc();
        }
    }
    return { field!(a, next_).read() } == { field!(b, next_).read() };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(5000)]
pub struct std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_
{
    #[offset(0)]
    #[byte_size(4992)]
    #[array_len(624)]
    x_: Box<[u64]>,
    #[offset(4992)]
    next_: usize,
}
impl std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ { pub fn min ( ) -> u64 { return 0_u64 ;
} pub fn max ( ) -> u64 { return   ! 0_u64 >> ( (   (64 as i32 ) as u64   ) . wrapping_sub (   32_u64 as u64   ) )   ;
} pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, x_).write((0..624).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, next_).write(0_usize );   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::seed ( LvalueRef::bind(this.clone()) ,  5489 as u64   , ) }   ;
} pub  fn constructor_2(this: Ptr<Self>, mut value: u64 , ) { field!(this, x_).write((0..624).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, next_).write(0_usize );   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::seed ( LvalueRef::bind(this.clone()) , value , ) }   ;
} pub fn seed ( this: LvalueRef<Self> , mut value : u64 , ) { let this = this.as_pointer(); let __rhs =   value & ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } )   ;
array_elem!(this , x_, 0 ) .write( __rhs ) ;
{ let mut i : usize = 1_usize ;
;
;
'loop_: while   i < ( 624_u64 as usize )   { 'for_body: { let mut x : u64 =   array_elem!(this , x_, ( i ) . wrapping_sub ( 1_usize ) ) .read()   ;
;
;
let __rhs =   ( ( (   1812433253_u64 as u64   ) . wrapping_mul (     x ^ (   x >> ( (   32_u64 as u64   ) . wrapping_sub ( 2_u64 ) )   )     ) ) . wrapping_add (   i as u64   ) ) & ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } )   ;
array_elem!(this , x_, i ) .write( __rhs ) ;
} i . prefix_inc () ;
} } field!(this , next_) .write(   624_u64 as usize   ) ;
} pub fn discard ( this: LvalueRef<Self> , mut n : u64 , ) { let this = this.as_pointer(); 'loop_: while   n != 0_u64   { 'for_body: { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((  this   ).clone()) , ) ;
} n . prefix_dec () ;
} } pub fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this = this.as_pointer(); if   field!(this , next_).read() >= ( 624_u64 as usize )   {   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::__generate ( LvalueRef::bind(this.clone()) , ) }   ;
} let mut z : u64 =   array_elem!(this , x_, field!(this , next_).read() ) .read()   ;
;
;
field!(this , next_) .with_mut(|__v| { __v. prefix_inc (); }) ;
z ^=   (   z >> 11_u64   ) & 4294967295_u64   ;
z ^=   (   z << 7_u64   ) & 2636928640_u64   ;
z ^=   (   z << 15_u64   ) & 4022730752_u64   ;
z ^=   z >> 18_u64   ;
return z ;
} fn __generate ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut lower : u64 = (   (   1_u64 << 31_u64   ) as u64   ) . wrapping_sub ( 1_u64 ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < ( 624_u64 as usize )   { 'for_body: { let mut y : u64 =   (   ( array_elem!(this , x_, i ) .read() ) & ! lower   ) | (   ( array_elem!(this , x_, (   ( ( i ) . wrapping_add ( 1_usize ) ) as u64   ) . wrapping_rem (   624_u64 as u64   ) ) .read() ) & lower   )   ;
;
;
array_elem!(this , x_, i ) .write(   ( ( array_elem!(this , x_, (   (   i as u64   ) . wrapping_add (   397_u64 as u64   )   ) . wrapping_rem (   624_u64 as u64   ) ) .read() ) ^ (   y >> 1   ) ) ^ ( if   (   y & 1_u64   ) != 0_u64   { 2567483615_u64 } else { 0_u64 } )   ) ;
} i . prefix_inc () ;
} } field!(this , next_) .write( 0_usize ) ;
} pub fn seed_7_class_std_seed_seq_void ( this: LvalueRef<Self> , seq: LvalueRef<std_seed_seq >, ) { let this = this.as_pointer(); let seq = seq.as_pointer(); let mut words : usize =   (   ( (   32_u64 as u64   ) . wrapping_add ( 31_u64 ) ) as u64   ) . wrapping_div ( 32_u64 ) as usize   ;
;
;
object!(mut values,  CxxVector<u32>  , |values| CxxVector::construct( values , (   (   624_u64 as u64   ) . wrapping_mul (   words as u64   ) as usize    ,)) ); ;
;
{ temporary!(__tmp_4: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_5: Value<RandomAccessIterator<u32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { let __object = (seq ).clone(); temporary!(__tmp_4 = Rc::new(RefCell::new((values ).begin() ))); temporary!(__tmp_5 = Rc::new(RefCell::new((values ).end() ))); std_seed_seq::generate_8_class___gnu_cxx___normal_iterator_unsigned_int_ptr__class_std_vector_unsigned_int___ ( LvalueRef::bind(__object) , ParameterObject::bind(__tmp_4.as_pointer()) , ParameterObject::bind(__tmp_5.as_pointer()) , ) }   } ;
let mut zero : bool = true ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < ( 624_u64 as usize )   { 'for_body: { let mut sum : u64 = 0_u64 ;
;
;
{ let mut j : usize = words ;
;
;
'loop_: while   j . postfix_dec () > 0_usize   { sum = (   ( sum << 16 ) << 16   ) . wrapping_add (   (  (values ).element( ( ( i ) . wrapping_mul ( words ) ) . wrapping_add ( j )  ) .read()  ) as u64   ) ;
;
} } let __rhs =   sum & ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } )   ;
array_elem!(this , x_, i ) .write( __rhs ) ;
if if   i == 0_usize   {   (   ( array_elem!(this , x_, 0 ) .read() ) >> 31_u64   ) != 0_u64   } else {   ( array_elem!(this , x_, i ) .read() ) != 0_u64   } { zero = false ;
} } i . prefix_inc () ;
} } if zero { array_elem!(this , x_, 0 ) .write(   1_u64 << ( (   32_u64 as u64   ) . wrapping_sub ( 1_u64 ) )   ) ;
} field!(this , next_) .write(   624_u64 as usize   ) ;
} }
thread_local!(
    pub static default_seed_56: Value<u64> = Rc::new(RefCell::new(5489_u64));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2504)]
pub struct std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_
{
    #[offset(0)]
    #[byte_size(2496)]
    #[array_len(312)]
    x_: Box<[u64]>,
    #[offset(2496)]
    next_: usize,
}
impl std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ { pub fn min ( ) -> u64 { return 0_u64 ;
} pub fn max ( ) -> u64 { return   ! 0_u64 >> ( (   (64 as i32 ) as u64   ) . wrapping_sub (   64_u64 as u64   ) )   ;
} pub  fn constructor_1(this: Ptr<Self>, ) { field!(this, x_).write((0..312).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, next_).write(0_usize );   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::seed ( LvalueRef::bind(this.clone()) ,  5489 as u64   , ) }   ;
} pub  fn constructor_2(this: Ptr<Self>, mut value: u64 , ) { field!(this, x_).write((0..312).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, next_).write(0_usize );   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::seed ( LvalueRef::bind(this.clone()) , value , ) }   ;
} pub fn seed ( this: LvalueRef<Self> , mut value : u64 , ) { let this = this.as_pointer(); let __rhs =   value & ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } )   ;
array_elem!(this , x_, 0 ) .write( __rhs ) ;
{ let mut i : usize = 1_usize ;
;
;
'loop_: while   i < ( 312_u64 as usize )   { 'for_body: { let mut x : u64 =   array_elem!(this , x_, ( i ) . wrapping_sub ( 1_usize ) ) .read()   ;
;
;
let __rhs =   ( ( (   6364136223846793005_u64 as u64   ) . wrapping_mul (     x ^ (   x >> ( (   64_u64 as u64   ) . wrapping_sub ( 2_u64 ) )   )     ) ) . wrapping_add (   i as u64   ) ) & ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } )   ;
array_elem!(this , x_, i ) .write( __rhs ) ;
} i . prefix_inc () ;
} } field!(this , next_) .write(   312_u64 as usize   ) ;
} pub fn discard ( this: LvalueRef<Self> , mut n : u64 , ) { let this = this.as_pointer(); 'loop_: while   n != 0_u64   { 'for_body: { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((  this   ).clone()) , ) ;
} n . prefix_dec () ;
} } pub fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this = this.as_pointer(); if   field!(this , next_).read() >= ( 312_u64 as usize )   {   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::__generate ( LvalueRef::bind(this.clone()) , ) }   ;
} let mut z : u64 =   array_elem!(this , x_, field!(this , next_).read() ) .read()   ;
;
;
field!(this , next_) .with_mut(|__v| { __v. prefix_inc (); }) ;
z ^=   (   z >> 29_u64   ) & 6148914691236517205_u64   ;
z ^=   (   z << 17_u64   ) & 8202884508482404352_u64   ;
z ^=   (   z << 37_u64   ) & 18444473444759240704_u64   ;
z ^=   z >> 43_u64   ;
return z ;
} fn __generate ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); let mut lower : u64 = (   (   1_u64 << 31_u64   ) as u64   ) . wrapping_sub ( 1_u64 ) ;
;
;
{ let mut i : usize = 0_usize ;
;
;
'loop_: while   i < ( 312_u64 as usize )   { 'for_body: { let mut y : u64 =   (   ( array_elem!(this , x_, i ) .read() ) & ! lower   ) | (   ( array_elem!(this , x_, (   ( ( i ) . wrapping_add ( 1_usize ) ) as u64   ) . wrapping_rem (   312_u64 as u64   ) ) .read() ) & lower   )   ;
;
;
array_elem!(this , x_, i ) .write(   ( ( array_elem!(this , x_, (   (   i as u64   ) . wrapping_add (   156_u64 as u64   )   ) . wrapping_rem (   312_u64 as u64   ) ) .read() ) ^ (   y >> 1   ) ) ^ ( if   (   y & 1_u64   ) != 0_u64   { 13043109905998158313_u64 } else { 0_u64 } )   ) ;
} i . prefix_inc () ;
} } field!(this , next_) .write( 0_usize ) ;
} }
thread_local!(
    pub static default_seed_60: Value<u32> = Rc::new(RefCell::new(19780503_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(208)]
pub struct std_subtract_with_carry_engine_unsigned_long__24__10__24_ {
    #[offset(0)]
    #[byte_size(192)]
    #[array_len(24)]
    x_: Box<[u64]>,
    #[offset(192)]
    carry_: u64,
    #[offset(200)]
    next_: usize,
}
impl std_subtract_with_carry_engine_unsigned_long__24__10__24_ {
    pub fn min() -> u64 {
        return 0_u64;
    }
    pub fn max() -> u64 {
        return ((1_u64 << 24_u64) as u64).wrapping_sub(1_u64);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x_).write((0..24).map(|_| 0_u64).collect::<Box<[u64]>>());
        field!(this, carry_).write(0_u64);
        field!(this, next_).write(0_usize);
        {
            std_subtract_with_carry_engine_unsigned_long__24__10__24_::seed(
                LvalueRef::bind(this.clone()),
                0_u64,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, x_).write((0..24).map(|_| 0_u64).collect::<Box<[u64]>>());
        field!(this, carry_).write(0_u64);
        field!(this, next_).write(0_usize);
        {
            std_subtract_with_carry_engine_unsigned_long__24__10__24_::seed(
                LvalueRef::bind(this.clone()),
                value,
            )
        };
    }
    pub fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_pointer();
        object!(
            values,
            std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::constructor_2(
                if value == 0_u64 {
                    19780503 as u32
                } else {
                    ((value).wrapping_rem(2147483563_u64)) as u32
                }
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (24_u64 as usize) {
                'for_body: {
                    let mut sum: u64 = 0_u64;
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while j
                            < ((((24_u64 as u64).wrapping_add(31_u64)) as u64).wrapping_div(32_u64)
                                as usize)
                        {
                            'for_body: {
                                sum = {
                                    ( sum ) . wrapping_add (   ( ( { std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ :: operator_call ( LvalueRef::bind(values .as_pointer() ) , ) } ) as u64 ) << ( ( 32_usize ) . wrapping_mul ( j ) )   )
                                };
                            }
                            j.prefix_inc();
                        }
                    }
                    let __rhs = sum
                        & ({ std_subtract_with_carry_engine_unsigned_long__24__10__24_::max() });
                    array_elem!(this, x_, i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
        field!(this, carry_).write(
            if (array_elem!(this, x_, (24_u64 as u64).wrapping_sub(1_u64)).read()) == 0_u64 {
                1
            } else {
                0
            } as u64,
        );
        field!(this, next_).write(0_usize);
    }
    pub fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_pointer();
        'loop_: while n != 0_u64 {
            'for_body: {
                std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(
                    LvalueRef::bind((this).clone()),
                );
            }
            n.prefix_dec();
        }
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        let mut a: u64 = array_elem!(
            this,
            x_,
            if field!(this, next_).read() >= (10_u64 as usize) {
                (field!(this, next_).read() as u64).wrapping_sub(10_u64 as u64)
            } else {
                ((field!(this, next_).read() as u64).wrapping_add(24_u64 as u64))
                    .wrapping_sub(10_u64 as u64)
            }
        )
        .read();
        let mut b: u64 = (array_elem!(this, x_, field!(this, next_).read()).read())
            .wrapping_add(field!(this, carry_).read());
        field!(this, carry_).write(if a >= b { 0 } else { 1 } as u64);
        let mut result: u64 = ((a).wrapping_sub(b))
            & ({ std_subtract_with_carry_engine_unsigned_long__24__10__24_::max() });
        array_elem!(this, x_, field!(this, next_).read()).write(result);
        field!(this, next_).write(
            if (field!(this, next_).read()).wrapping_add(1_usize) == (24_u64 as usize) {
                0_usize
            } else {
                (field!(this, next_).read()).wrapping_add(1_usize)
            },
        );
        return result;
    }
}
thread_local!(
    pub static default_seed_64: Value<u32> = Rc::new(RefCell::new(19780503_u32));
);
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std_subtract_with_carry_engine_unsigned_long__48__5__12_ {
    #[offset(0)]
    #[byte_size(96)]
    #[array_len(12)]
    x_: Box<[u64]>,
    #[offset(96)]
    carry_: u64,
    #[offset(104)]
    next_: usize,
}
impl std_subtract_with_carry_engine_unsigned_long__48__5__12_ {
    pub fn min() -> u64 {
        return 0_u64;
    }
    pub fn max() -> u64 {
        return ((1_u64 << 48_u64) as u64).wrapping_sub(1_u64);
    }
    pub fn constructor_1(this: Ptr<Self>) {
        field!(this, x_).write((0..12).map(|_| 0_u64).collect::<Box<[u64]>>());
        field!(this, carry_).write(0_u64);
        field!(this, next_).write(0_usize);
        {
            std_subtract_with_carry_engine_unsigned_long__48__5__12_::seed(
                LvalueRef::bind(this.clone()),
                0_u64,
            )
        };
    }
    pub fn constructor_2(this: Ptr<Self>, mut value: u64) {
        field!(this, x_).write((0..12).map(|_| 0_u64).collect::<Box<[u64]>>());
        field!(this, carry_).write(0_u64);
        field!(this, next_).write(0_usize);
        {
            std_subtract_with_carry_engine_unsigned_long__48__5__12_::seed(
                LvalueRef::bind(this.clone()),
                value,
            )
        };
    }
    pub fn seed(this: LvalueRef<Self>, mut value: u64) {
        let this = this.as_pointer();
        object!(
            values,
            std_linear_congruential_engine_unsigned_int__40014__0__2147483563_::constructor_2(
                if value == 0_u64 {
                    19780503 as u32
                } else {
                    ((value).wrapping_rem(2147483563_u64)) as u32
                }
            )
        );
        {
            let mut i: usize = 0_usize;
            'loop_: while i < (12_u64 as usize) {
                'for_body: {
                    let mut sum: u64 = 0_u64;
                    {
                        let mut j: usize = 0_usize;
                        'loop_: while j
                            < ((((48_u64 as u64).wrapping_add(31_u64)) as u64).wrapping_div(32_u64)
                                as usize)
                        {
                            'for_body: {
                                sum = {
                                    ( sum ) . wrapping_add (   ( ( { std_linear_congruential_engine_unsigned_int__40014__0__2147483563_ :: operator_call ( LvalueRef::bind(values .as_pointer() ) , ) } ) as u64 ) << ( ( 32_usize ) . wrapping_mul ( j ) )   )
                                };
                            }
                            j.prefix_inc();
                        }
                    }
                    let __rhs =
                        sum & ({ std_subtract_with_carry_engine_unsigned_long__48__5__12_::max() });
                    array_elem!(this, x_, i).write(__rhs);
                }
                i.prefix_inc();
            }
        }
        field!(this, carry_).write(
            if (array_elem!(this, x_, (12_u64 as u64).wrapping_sub(1_u64)).read()) == 0_u64 {
                1
            } else {
                0
            } as u64,
        );
        field!(this, next_).write(0_usize);
    }
    pub fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_pointer();
        'loop_: while n != 0_u64 {
            'for_body: {
                std_subtract_with_carry_engine_unsigned_long__48__5__12_::operator_call(
                    LvalueRef::bind((this).clone()),
                );
            }
            n.prefix_dec();
        }
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        let mut a: u64 = array_elem!(
            this,
            x_,
            if field!(this, next_).read() >= (5_u64 as usize) {
                (field!(this, next_).read() as u64).wrapping_sub(5_u64 as u64)
            } else {
                ((field!(this, next_).read() as u64).wrapping_add(12_u64 as u64))
                    .wrapping_sub(5_u64 as u64)
            }
        )
        .read();
        let mut b: u64 = (array_elem!(this, x_, field!(this, next_).read()).read())
            .wrapping_add(field!(this, carry_).read());
        field!(this, carry_).write(if a >= b { 0 } else { 1 } as u64);
        let mut result: u64 = ((a).wrapping_sub(b))
            & ({ std_subtract_with_carry_engine_unsigned_long__48__5__12_::max() });
        array_elem!(this, x_, field!(this, next_).read()).write(result);
        field!(this, next_).write(
            if (field!(this, next_).read()).wrapping_add(1_usize) == (12_u64 as usize) {
                0_usize
            } else {
                (field!(this, next_).read()).wrapping_add(1_usize)
            },
        );
        return result;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(216)]
pub struct std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_
{
    #[offset(0)]
    #[byte_size(208)]
    engine_: std_subtract_with_carry_engine_unsigned_long__24__10__24_,
    #[offset(208)]
    used_: usize,
}
impl std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ {
    pub fn min() -> u64 {
        return { std_subtract_with_carry_engine_unsigned_long__24__10__24_::min() };
    }
    pub fn max() -> u64 {
        return { std_subtract_with_carry_engine_unsigned_long__24__10__24_::max() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_1(field_ptr!(
            this, engine_
        ));
        field!(this, used_).write(0_usize);
    }
    pub fn constructor_3(this: Ptr<Self>, mut value: u64) {
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_2(
            field_ptr!(this, engine_),
            value,
        );
        field!(this, used_).write(0_usize);
    }
    pub fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_pointer();
        'loop_: while n != 0_u64 {
            'for_body: {
                std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind((  this   ).clone()) , ) ;
            }
            n.prefix_dec();
        }
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        if field!(this, used_).read() >= (23_u64 as usize) {
            {
                std_subtract_with_carry_engine_unsigned_long__24__10__24_::discard(
                    LvalueRef::bind(field_ptr!(this, engine_)),
                    (223_u64 as u64).wrapping_sub(field!(this, used_).read() as u64),
                )
            };
            field!(this, used_).write(0_usize);
        }
        field!(this, used_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(
                LvalueRef::bind(field_ptr!(this, engine_)),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(120)]
pub struct std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_
{
    #[offset(0)]
    #[byte_size(112)]
    engine_: std_subtract_with_carry_engine_unsigned_long__48__5__12_,
    #[offset(112)]
    used_: usize,
}
impl std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ {
    pub fn min() -> u64 {
        return { std_subtract_with_carry_engine_unsigned_long__48__5__12_::min() };
    }
    pub fn max() -> u64 {
        return { std_subtract_with_carry_engine_unsigned_long__48__5__12_::max() };
    }
    pub fn constructor_1(this: Ptr<Self>) {
        std_subtract_with_carry_engine_unsigned_long__48__5__12_::constructor_1(field_ptr!(
            this, engine_
        ));
        field!(this, used_).write(0_usize);
    }
    pub fn constructor_3(this: Ptr<Self>, mut value: u64) {
        std_subtract_with_carry_engine_unsigned_long__48__5__12_::constructor_2(
            field_ptr!(this, engine_),
            value,
        );
        field!(this, used_).write(0_usize);
    }
    pub fn discard(this: LvalueRef<Self>, mut n: u64) {
        let this = this.as_pointer();
        'loop_: while n != 0_u64 {
            'for_body: {
                std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind((  this   ).clone()) , ) ;
            }
            n.prefix_dec();
        }
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u64 {
        let this = this.as_pointer();
        if field!(this, used_).read() >= (11_u64 as usize) {
            {
                std_subtract_with_carry_engine_unsigned_long__48__5__12_::discard(
                    LvalueRef::bind(field_ptr!(this, engine_)),
                    (389_u64 as u64).wrapping_sub(field!(this, used_).read() as u64),
                )
            };
            field!(this, used_).write(0_usize);
        }
        field!(this, used_).with_mut(|__v| {
            __v.prefix_inc();
        });
        return {
            std_subtract_with_carry_engine_unsigned_long__48__5__12_::operator_call(
                LvalueRef::bind(field_ptr!(this, engine_)),
            )
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(2064)]
pub struct std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_
{
    #[offset(0)]
    #[byte_size(8)]
    engine_: std_linear_congruential_engine_unsigned_long__16807__0__2147483647_,
    #[offset(8)]
    #[byte_size(2048)]
    #[array_len(256)]
    values_: Box<[u64]>,
    #[offset(2056)]
    y_: u64,
}
impl std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ { pub fn min ( ) -> u64 { return   { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::min ( ) }   ;
} pub fn max ( ) -> u64 { return   { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::max ( ) }   ;
} pub  fn constructor_1(this: Ptr<Self>, ) { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_1(field_ptr!(this, engine_)) ;
field!(this, values_).write((0..256).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, y_).write(0_u64 );   { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::__initialize ( LvalueRef::bind(this.clone()) , ) }   ;
} pub  fn constructor_3(this: Ptr<Self>, mut value: u64 , ) { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_2(field_ptr!(this, engine_), value ) ;
field!(this, values_).write((0..256).map(|_| 0_u64).collect::<Box<[u64 ]>>() ); field!(this, y_).write(0_u64 );   { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::__initialize ( LvalueRef::bind(this.clone()) , ) }   ;
} pub fn discard ( this: LvalueRef<Self> , mut n : u64 , ) { let this = this.as_pointer(); 'loop_: while   n != 0_u64   { 'for_body: { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind((  this   ).clone()) , ) ;
} n . prefix_dec () ;
} } pub fn operator_call ( this: LvalueRef<Self> , ) -> u64 { let this = this.as_pointer(); let mut j : usize =   (   ( 256_u64 as f64 ) * (   ( ( ( field!(this , y_).read() ) . wrapping_sub (   ( { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::min ( ) } ) as u64   ) ) as f64 ) / (   ( ( (   ( { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::max ( ) } ) as u64   ) . wrapping_sub (   ( { std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::min ( ) } ) as u64   ) ) as f64 ) + 1_f64   )   )   ) as usize   ;
;
;
field!(this , y_) .write(   array_elem!(this , values_, j ) .read()   ) ;
let __rhs =   { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ :: operator_call ( LvalueRef::bind(field_ptr!(this , engine_) ) , ) }   ;
array_elem!(this , values_, j ) .write( __rhs ) ;
return field!(this , y_).read() ;
} fn __initialize ( this: LvalueRef<Self> , ) { let this = this.as_pointer(); { let mut i : usize = 0_usize ;
;
;
'loop_: while   i < ( 256_u64 as usize )   { 'for_body: { let __rhs =   { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ :: operator_call ( LvalueRef::bind(field_ptr!(this , engine_) ) , ) }   ;
array_elem!(this , values_, i ) .write( __rhs ) ;
} i . prefix_inc () ;
} } let __rhs =   { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_ :: operator_call ( LvalueRef::bind(field_ptr!(this , engine_) ) , ) }   ;
field!(this , y_) .write( __rhs ) ;
} }
#[derive(TypeTraits, CppRecord, Destructible, TriviallyDestructible)]
#[byte_size(1)]
pub struct std_random_device {}
impl std_random_device {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, _a0: LvalueRef<Const<Vec<i8>>>) {
        let _a0 = _a0.const_cast();
    }
    pub fn min() -> u32 {
        return 0_u32;
    }
    pub fn max() -> u32 {
        return 4294967295_u32;
    }
    pub fn entropy(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return 32_f64;
    }
    pub fn operator_call(this: LvalueRef<Self>) -> u32 {
        let this = this.as_pointer();
        let mut value: u32 = 0_u32;
        let mut file: Ptr<CFile> = match CFile::open(
            &(Ptr::<i8>::from_string_literal(b"/dev/urandom")).to_c_u8_bytes(),
            &(Ptr::<i8>::from_string_literal(b"rb")).to_c_u8_bytes(),
        ) {
            Some(__f) => Ptr::alloc(__f),
            None => Ptr::null(),
        };
        if !((file).is_null()) {
            {
                let mut i: i32 = 0;
                'loop_: while i < 4 {
                    'for_body: {
                        value = { value << 8 } | { ((file).getc() & 255) as u32 };
                    }
                    i.prefix_inc();
                }
            }
            libcc2rs::c_fclose((file).clone());
        }
        return value;
    }
}
impl Default for std_random_device {
    fn default() -> Self {
        { std_random_device {} }
    }
}
pub fn generate_canonical_70(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f64 {
    let g = g.as_pointer();
    let mut digits: usize = (53 as i32) as usize;
    let mut bits: usize = if digits < (53_u64 as usize) {
        digits as u64
    } else {
        53_u64
    } as usize;
    let mut range: f64 = (((({
        std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( )
    }) as f64)
        - (({
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( )
        }) as f64))
        + 1_f64) as f64;
    let mut range_bits : usize =   ( (  ( ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } ) as f64 ) - ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as f64 ) ) + 1_f64   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if count < 1_usize { 1_usize } else { count };
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                sum += {
                    ( (   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   ) ) as f64
                } * { scale };
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let mut result: f64 = sum / scale;
    if result >= 1_f64 {
        return libcc2rs::math::nextafter(1_f64, 0_f64);
    }
    return result;
}
pub fn generate_canonical_71(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f32 {
    let g = g.as_pointer();
    let mut digits: usize = (24 as i32) as usize;
    let mut bits: usize = if digits < (24_u64 as usize) {
        digits as u64
    } else {
        24_u64
    } as usize;
    let mut range: f32 = (((({
        std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( )
    }) as f64)
        - (({
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( )
        }) as f64))
        + 1_f64) as f32;
    let mut range_bits : usize =   ( (  ( ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } ) as f64 ) - ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as f64 ) ) + 1_f64   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if count < 1_usize { 1_usize } else { count };
    let mut sum: f32 = 0_f32;
    let mut scale: f32 = 1_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                sum += {
                    ( (   { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64   ) ) as f32
                } * { scale };
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let mut result: f32 = sum / scale;
    if result >= 1_f32 {
        return libcc2rs::math::nextafterf(1_f32, 0_f32);
    }
    return result;
}
pub fn generate_canonical_72(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f64 {
    let g = g.as_pointer();
    let mut digits: usize = (53 as i32) as usize;
    let mut bits: usize = if digits < (53_u64 as usize) {
        digits as u64
    } else {
        53_u64
    } as usize;
    let mut range: f64 = (((({
        std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( )
    }) as f64)
        - (({
            std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( )
        }) as f64))
        + 1_f64) as f64;
    let mut range_bits : usize =   ( (  ( ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as f64 ) - ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as f64 ) ) + 1_f64   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if count < 1_usize { 1_usize } else { count };
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                sum += {
                    ( (   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   ) ) as f64
                } * { scale };
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let mut result: f64 = sum / scale;
    if result >= 1_f64 {
        return libcc2rs::math::nextafter(1_f64, 0_f64);
    }
    return result;
}
pub fn generate_canonical_73(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f32 {
    let g = g.as_pointer();
    let mut digits: usize = (24 as i32) as usize;
    let mut bits: usize = if digits < (24_u64 as usize) {
        digits as u64
    } else {
        24_u64
    } as usize;
    let mut range: f32 = (((({
        std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( )
    }) as f64)
        - (({
            std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( )
        }) as f64))
        + 1_f64) as f32;
    let mut range_bits : usize =   ( (  ( ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as f64 ) - ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as f64 ) ) + 1_f64   ).log2() ) as usize   ;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if count < 1_usize { 1_usize } else { count };
    let mut sum: f32 = 0_f32;
    let mut scale: f32 = 1_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                sum += {
                    ( (   { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64   ) ) as f32
                } * { scale };
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let mut result: f32 = sum / scale;
    if result >= 1_f32 {
        return libcc2rs::math::nextafterf(1_f32, 0_f32);
    }
    return result;
}
pub fn generate_canonical_74(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f64 {
    let g = g.as_pointer();
    let mut digits: usize = (53 as i32) as usize;
    let mut bits: usize = if digits < (53_u64 as usize) {
        digits as u64
    } else {
        53_u64
    } as usize;
    let mut range: f64 =
        (((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() })
            as f64)
            - (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                as f64))
            + 1_f64) as f64;
    let mut range_bits: usize =
        ((((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() })
            as f64)
            - (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                as f64))
            + 1_f64)
            .log2()) as usize;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if count < 1_usize { 1_usize } else { count };
    let mut sum: f64 = 0_f64;
    let mut scale: f64 = 1_f64;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                sum += {
                    ( (   { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) } ) as u64   ) ) as f64
                } * { scale };
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let mut result: f64 = sum / scale;
    if result >= 1_f64 {
        return libcc2rs::math::nextafter(1_f64, 0_f64);
    }
    return result;
}
pub fn generate_canonical_75(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f32 {
    let g = g.as_pointer();
    let mut digits: usize = (24 as i32) as usize;
    let mut bits: usize = if digits < (24_u64 as usize) {
        digits as u64
    } else {
        24_u64
    } as usize;
    let mut range: f32 =
        (((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() })
            as f64)
            - (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                as f64))
            + 1_f64) as f32;
    let mut range_bits: usize =
        ((((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() })
            as f64)
            - (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                as f64))
            + 1_f64)
            .log2()) as usize;
    let mut count: usize =
        (((bits).wrapping_add(range_bits)).wrapping_sub(1_usize)).wrapping_div(range_bits);
    count = if count < 1_usize { 1_usize } else { count };
    let mut sum: f32 = 0_f32;
    let mut scale: f32 = 1_f32;
    {
        let mut i: usize = 0_usize;
        'loop_: while i < count {
            'for_body: {
                sum += {
                    ( (   { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ :: operator_call ( LvalueRef::bind((g ).clone()) , ) }   ) . wrapping_sub (   ( { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min ( ) } ) as u64   ) ) as f32
                } * { scale };
                scale *= range;
            }
            i.prefix_inc();
        }
    }
    let mut result: f32 = sum / scale;
    if result >= 1_f32 {
        return libcc2rs::math::nextafterf(1_f32, 0_f32);
    }
    return result;
}
pub fn __canonical_76(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f64 {
    let g = g.as_pointer();
    return { generate_canonical_70(LvalueRef::bind((g).clone())) };
}
pub fn __canonical_77(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) -> f32 {
    let g = g.as_pointer();
    return { generate_canonical_71(LvalueRef::bind((g).clone())) };
}
pub fn __canonical_78(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f64 {
    let g = g.as_pointer();
    return { generate_canonical_72(LvalueRef::bind((g).clone())) };
}
pub fn __canonical_79(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) -> f32 {
    let g = g.as_pointer();
    return { generate_canonical_73(LvalueRef::bind((g).clone())) };
}
pub fn __canonical_80(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f64 {
    let g = g.as_pointer();
    return { generate_canonical_74(LvalueRef::bind((g).clone())) };
}
pub fn __canonical_81(
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) -> f32 {
    let g = g.as_pointer();
    return { generate_canonical_75(LvalueRef::bind((g).clone())) };
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_uniform_real_distribution___param_type {
    #[offset(0)]
    a_: f64,
    #[offset(8)]
    b_: f64,
}
impl std_uniform_real_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_uniform_real_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_uniform_real_distribution___param_type,
}
impl std_uniform_real_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        std_uniform_real_distribution___param_type::constructor_2(field_ptr!(this, param_), a, b);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_real_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_real_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_real_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_real_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            ({ { __canonical_76(LvalueRef::bind((g).clone())) } } * {
                ({
                    {
                        std_uniform_real_distribution___param_type::b(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                } - {
                    {
                        std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                })
            })
        } + {
            { std_uniform_real_distribution___param_type::a(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_real_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            ({ { __canonical_78(LvalueRef::bind((g).clone())) } } * {
                ({
                    {
                        std_uniform_real_distribution___param_type::b(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                } - {
                    {
                        std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                })
            })
        } + {
            { std_uniform_real_distribution___param_type::a(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_real_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            ({ { __canonical_80(LvalueRef::bind((g).clone())) } } * {
                ({
                    {
                        std_uniform_real_distribution___param_type::b(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                } - {
                    {
                        std_uniform_real_distribution___param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                })
            })
        } + {
            { std_uniform_real_distribution___param_type::a(LvalueRef::bind((param).clone())) }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_uniform_real_distribution_float__param_type {
    #[offset(0)]
    a_: f32,
    #[offset(4)]
    b_: f32,
}
impl std_uniform_real_distribution_float__param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: f32, mut b: f32) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_uniform_real_distribution_float_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_uniform_real_distribution_float__param_type,
}
impl std_uniform_real_distribution_float_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: f32, mut b: f32) {
        std_uniform_real_distribution_float__param_type::constructor_2(
            field_ptr!(this, param_),
            a,
            b,
        );
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_real_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_real_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_uniform_real_distribution_float_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_uniform_real_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            ({ { __canonical_77(LvalueRef::bind((g).clone())) } } * {
                ({
                    {
                        std_uniform_real_distribution_float__param_type::b(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                } - {
                    {
                        std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                })
            })
        } + {
            { std_uniform_real_distribution_float__param_type::a(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_uniform_real_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            ({ { __canonical_79(LvalueRef::bind((g).clone())) } } * {
                ({
                    {
                        std_uniform_real_distribution_float__param_type::b(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                } - {
                    {
                        std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                })
            })
        } + {
            { std_uniform_real_distribution_float__param_type::a(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_uniform_real_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            ({ { __canonical_81(LvalueRef::bind((g).clone())) } } * {
                ({
                    {
                        std_uniform_real_distribution_float__param_type::b(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                } - {
                    {
                        std_uniform_real_distribution_float__param_type::a(LvalueRef::bind(
                            (param).clone(),
                        ))
                    }
                })
            })
        } + {
            { std_uniform_real_distribution_float__param_type::a(LvalueRef::bind((param).clone())) }
        };
    }
}
pub fn operator_eq_82(
    x: LvalueRef<Const<std_bernoulli_distribution>>,
    y: LvalueRef<Const<std_bernoulli_distribution>>,
) -> bool {
    let x = x.const_cast();
    let y = y.const_cast();
    return {
        operator_eq_83(
            LvalueRef::bind(field_ptr!(x, param_)),
            LvalueRef::bind(field_ptr!(y, param_)),
        )
    };
}
pub fn operator_ne_84(
    x: LvalueRef<Const<std_bernoulli_distribution>>,
    y: LvalueRef<Const<std_bernoulli_distribution>>,
) -> bool {
    let x = x.const_cast();
    let y = y.const_cast();
    return !({ operator_eq_82(LvalueRef::bind((x).clone()), LvalueRef::bind((y).clone())) });
}
pub fn operator_eq_83(
    x: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    y: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
) -> bool {
    let x = x.const_cast();
    let y = y.const_cast();
    return { field!(x, p_).read() } == { field!(y, p_).read() };
}
pub fn operator_ne_85(
    x: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    y: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
) -> bool {
    let x = x.const_cast();
    let y = y.const_cast();
    return !({ operator_eq_83(LvalueRef::bind((x).clone()), LvalueRef::bind((y).clone())) });
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_bernoulli_distribution_param_type {
    #[offset(0)]
    p_: f64,
}
impl std_bernoulli_distribution_param_type {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: f64) {
        field!(this, p_).write(p);
    }
    pub fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, p_).read();
    }
}
impl Default for std_bernoulli_distribution_param_type {
    fn default() -> Self {
        { std_bernoulli_distribution_param_type { p_: 0_f64 } }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_bernoulli_distribution {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_bernoulli_distribution_param_type,
}
impl std_bernoulli_distribution {
    pub fn constructor_1(this: Ptr<Self>) {
        this.write(<Self as Default>::default());
    }
    pub fn constructor_2(this: Ptr<Self>, mut p: f64) {
        std_bernoulli_distribution_param_type::constructor_2(field_ptr!(this, param_), p);
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) {
        let param = param.const_cast();
        field!(this, param_).write(param.read());
    }
    pub fn reset(this: LvalueRef<Self>) {
        let this = this.as_pointer();
    }
    pub fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return {
            std_bernoulli_distribution_param_type::p(LvalueRef::bind(field_ptr!(this, param_)))
        };
    }
    pub fn param_6(this: LvalueRef<Const<Self>>) -> std_bernoulli_distribution_param_type {
        let this = this.const_cast();
        return field!(this, param_).read();
    }
    pub fn param_7(
        this: LvalueRef<Self>,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) {
        let this = this.as_pointer();
        let param = param.const_cast();
        field!(this, param_).write(param.read());
    }
    pub fn min(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return false;
    }
    pub fn max(this: LvalueRef<Const<Self>>) -> bool {
        let this = this.const_cast();
        return true;
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> bool {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_bernoulli_distribution :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> bool {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_bernoulli_distribution :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> bool {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_bernoulli_distribution :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) -> bool {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { { __canonical_76(LvalueRef::bind((g).clone())) } } < {
            { std_bernoulli_distribution_param_type::p(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) -> bool {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { { __canonical_78(LvalueRef::bind((g).clone())) } } < {
            { std_bernoulli_distribution_param_type::p(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_bernoulli_distribution_param_type>>,
    ) -> bool {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { { __canonical_80(LvalueRef::bind((g).clone())) } } < {
            { std_bernoulli_distribution_param_type::p(LvalueRef::bind((param).clone())) }
        };
    }
}
impl Default for std_bernoulli_distribution {
    fn default() -> Self {
        {
            std_bernoulli_distribution {
                param_: <std_bernoulli_distribution_param_type>::default(),
            }
        }
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_exponential_distribution___param_type {
    #[offset(0)]
    lambda_: f64,
}
impl std_exponential_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut lambda: f64) {
        field!(this, lambda_).write(lambda);
    }
    pub fn lambda(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, lambda_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_exponential_distribution_double_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_exponential_distribution___param_type,
}
impl std_exponential_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut lambda: f64) {
        std_exponential_distribution___param_type::constructor_2(field_ptr!(this, param_), lambda);
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_exponential_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_exponential_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_exponential_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_exponential_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { -(1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln() } / {
            { std_exponential_distribution___param_type::lambda(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_exponential_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { -(1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln() } / {
            { std_exponential_distribution___param_type::lambda(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_exponential_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { -(1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln() } / {
            { std_exponential_distribution___param_type::lambda(LvalueRef::bind((param).clone())) }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_normal_distribution___param_type {
    #[offset(0)]
    mean_: f64,
    #[offset(8)]
    stddev_: f64,
}
impl std_normal_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut mean: f64, mut stddev: f64) {
        field!(this, mean_).write(mean);
        field!(this, stddev_).write(stddev);
    }
    pub fn mean(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, mean_).read();
    }
    pub fn stddev(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, stddev_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(32)]
pub struct std_normal_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_normal_distribution___param_type,
    #[offset(16)]
    saved_: f64,
    #[offset(24)]
    has_saved_: bool,
}
impl std_normal_distribution_double_ {
    pub fn constructor_1(this: Ptr<Self>) {
        std_normal_distribution_double_::constructor_2(this.clone(), 0_f64, 1_f64);
    }
    pub fn constructor_2(this: Ptr<Self>, mut mean: f64, mut stddev: f64) {
        std_normal_distribution___param_type::constructor_2(field_ptr!(this, param_), mean, stddev);
        field!(this, saved_).write(0_f64);
        field!(this, has_saved_).write(false);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_normal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_normal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_normal_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_normal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut result: f64 = field!(this, saved_).read();
        if field!(this, has_saved_).read() {
            field!(this, has_saved_).write(false);
        } else {
            let mut x: f64 = 0_f64;
            let mut y: f64 = 0_f64;
            let mut r2: f64 = 0_f64;
            let mut __do_while = true;
            'loop_: while __do_while || ((r2 > 1_f64) || (r2 == 0_f64)) {
                __do_while = false;
                x = (2_f64 * ({ __canonical_76(LvalueRef::bind((g).clone())) })) - 1_f64;
                y = (2_f64 * ({ __canonical_76(LvalueRef::bind((g).clone())) })) - 1_f64;
                r2 = (x * x) + (y * y);
            }
            let mut scale: f64 = (((-2_i32 as f64) * (r2).ln()) / r2).sqrt();
            field!(this, saved_).write(x * scale);
            field!(this, has_saved_).write(true);
            result = y * scale;
        }
        return {
            ({ result } * {
                { std_normal_distribution___param_type::stddev(LvalueRef::bind((param).clone())) }
            })
        } + {
            { std_normal_distribution___param_type::mean(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_normal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut result: f64 = field!(this, saved_).read();
        if field!(this, has_saved_).read() {
            field!(this, has_saved_).write(false);
        } else {
            let mut x: f64 = 0_f64;
            let mut y: f64 = 0_f64;
            let mut r2: f64 = 0_f64;
            let mut __do_while = true;
            'loop_: while __do_while || ((r2 > 1_f64) || (r2 == 0_f64)) {
                __do_while = false;
                x = (2_f64 * ({ __canonical_78(LvalueRef::bind((g).clone())) })) - 1_f64;
                y = (2_f64 * ({ __canonical_78(LvalueRef::bind((g).clone())) })) - 1_f64;
                r2 = (x * x) + (y * y);
            }
            let mut scale: f64 = (((-2_i32 as f64) * (r2).ln()) / r2).sqrt();
            field!(this, saved_).write(x * scale);
            field!(this, has_saved_).write(true);
            result = y * scale;
        }
        return {
            ({ result } * {
                { std_normal_distribution___param_type::stddev(LvalueRef::bind((param).clone())) }
            })
        } + {
            { std_normal_distribution___param_type::mean(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_normal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut result: f64 = field!(this, saved_).read();
        if field!(this, has_saved_).read() {
            field!(this, has_saved_).write(false);
        } else {
            let mut x: f64 = 0_f64;
            let mut y: f64 = 0_f64;
            let mut r2: f64 = 0_f64;
            let mut __do_while = true;
            'loop_: while __do_while || ((r2 > 1_f64) || (r2 == 0_f64)) {
                __do_while = false;
                x = (2_f64 * ({ __canonical_80(LvalueRef::bind((g).clone())) })) - 1_f64;
                y = (2_f64 * ({ __canonical_80(LvalueRef::bind((g).clone())) })) - 1_f64;
                r2 = (x * x) + (y * y);
            }
            let mut scale: f64 = (((-2_i32 as f64) * (r2).ln()) / r2).sqrt();
            field!(this, saved_).write(x * scale);
            field!(this, has_saved_).write(true);
            result = y * scale;
        }
        return {
            ({ result } * {
                { std_normal_distribution___param_type::stddev(LvalueRef::bind((param).clone())) }
            })
        } + {
            { std_normal_distribution___param_type::mean(LvalueRef::bind((param).clone())) }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_normal_distribution_float__param_type {
    #[offset(0)]
    mean_: f32,
    #[offset(4)]
    stddev_: f32,
}
impl std_normal_distribution_float__param_type {
    pub fn constructor_2(this: Ptr<Self>, mut mean: f32, mut stddev: f32) {
        field!(this, mean_).write(mean);
        field!(this, stddev_).write(stddev);
    }
    pub fn mean(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, mean_).read();
    }
    pub fn stddev(this: LvalueRef<Const<Self>>) -> f32 {
        let this = this.const_cast();
        return field!(this, stddev_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_normal_distribution_float_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_normal_distribution_float__param_type,
    #[offset(8)]
    saved_: f32,
    #[offset(12)]
    has_saved_: bool,
}
impl std_normal_distribution_float_ {
    pub fn constructor_2(this: Ptr<Self>, mut mean: f32, mut stddev: f32) {
        std_normal_distribution_float__param_type::constructor_2(
            field_ptr!(this, param_),
            mean,
            stddev,
        );
        field!(this, saved_).write(0_f32);
        field!(this, has_saved_).write(false);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_normal_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_normal_distribution_float_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_normal_distribution_float_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_normal_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut result: f32 = field!(this, saved_).read();
        if field!(this, has_saved_).read() {
            field!(this, has_saved_).write(false);
        } else {
            let mut x: f32 = 0_f32;
            let mut y: f32 = 0_f32;
            let mut r2: f32 = 0_f32;
            let mut __do_while = true;
            'loop_: while __do_while || ((r2 > 1_f32) || (r2 == 0_f32)) {
                __do_while = false;
                x = (2_f32 * ({ __canonical_77(LvalueRef::bind((g).clone())) })) - 1_f32;
                y = (2_f32 * ({ __canonical_77(LvalueRef::bind((g).clone())) })) - 1_f32;
                r2 = (x * x) + (y * y);
            }
            let mut scale: f32 = (((-2_i32 as f32) * (r2).ln()) / r2).sqrt();
            field!(this, saved_).write(x * scale);
            field!(this, has_saved_).write(true);
            result = y * scale;
        }
        return {
            ({ result } * {
                {
                    std_normal_distribution_float__param_type::stddev(LvalueRef::bind(
                        (param).clone(),
                    ))
                }
            })
        } + {
            { std_normal_distribution_float__param_type::mean(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_normal_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut result: f32 = field!(this, saved_).read();
        if field!(this, has_saved_).read() {
            field!(this, has_saved_).write(false);
        } else {
            let mut x: f32 = 0_f32;
            let mut y: f32 = 0_f32;
            let mut r2: f32 = 0_f32;
            let mut __do_while = true;
            'loop_: while __do_while || ((r2 > 1_f32) || (r2 == 0_f32)) {
                __do_while = false;
                x = (2_f32 * ({ __canonical_79(LvalueRef::bind((g).clone())) })) - 1_f32;
                y = (2_f32 * ({ __canonical_79(LvalueRef::bind((g).clone())) })) - 1_f32;
                r2 = (x * x) + (y * y);
            }
            let mut scale: f32 = (((-2_i32 as f32) * (r2).ln()) / r2).sqrt();
            field!(this, saved_).write(x * scale);
            field!(this, has_saved_).write(true);
            result = y * scale;
        }
        return {
            ({ result } * {
                {
                    std_normal_distribution_float__param_type::stddev(LvalueRef::bind(
                        (param).clone(),
                    ))
                }
            })
        } + {
            { std_normal_distribution_float__param_type::mean(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_normal_distribution_float__param_type>>,
    ) -> f32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut result: f32 = field!(this, saved_).read();
        if field!(this, has_saved_).read() {
            field!(this, has_saved_).write(false);
        } else {
            let mut x: f32 = 0_f32;
            let mut y: f32 = 0_f32;
            let mut r2: f32 = 0_f32;
            let mut __do_while = true;
            'loop_: while __do_while || ((r2 > 1_f32) || (r2 == 0_f32)) {
                __do_while = false;
                x = (2_f32 * ({ __canonical_81(LvalueRef::bind((g).clone())) })) - 1_f32;
                y = (2_f32 * ({ __canonical_81(LvalueRef::bind((g).clone())) })) - 1_f32;
                r2 = (x * x) + (y * y);
            }
            let mut scale: f32 = (((-2_i32 as f32) * (r2).ln()) / r2).sqrt();
            field!(this, saved_).write(x * scale);
            field!(this, has_saved_).write(true);
            result = y * scale;
        }
        return {
            ({ result } * {
                {
                    std_normal_distribution_float__param_type::stddev(LvalueRef::bind(
                        (param).clone(),
                    ))
                }
            })
        } + {
            { std_normal_distribution_float__param_type::mean(LvalueRef::bind((param).clone())) }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_lognormal_distribution___param_type {
    #[offset(0)]
    m_: f64,
    #[offset(8)]
    s_: f64,
}
impl std_lognormal_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut m: f64, mut s: f64) {
        field!(this, m_).write(m);
        field!(this, s_).write(s);
    }
    pub fn m(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, m_).read();
    }
    pub fn s(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, s_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_lognormal_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_lognormal_distribution___param_type,
    #[offset(16)]
    #[byte_size(32)]
    normal_: std_normal_distribution_double_,
}
impl std_lognormal_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut m: f64, mut s: f64) {
        std_lognormal_distribution___param_type::constructor_2(field_ptr!(this, param_), m, s);
        std_normal_distribution_double_::constructor_1(field_ptr!(this, normal_));
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_lognormal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_lognormal_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_lognormal_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_lognormal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return ( { ({   { std_lognormal_distribution___param_type::s ( LvalueRef::bind((param ).clone()) , ) }    } * {   { std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , ) }    })  } + {   { std_lognormal_distribution___param_type::m ( LvalueRef::bind((param ).clone()) , ) }    }  ).exp() ;
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_lognormal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return ( { ({   { std_lognormal_distribution___param_type::s ( LvalueRef::bind((param ).clone()) , ) }    } * {   { std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , ) }    })  } + {   { std_lognormal_distribution___param_type::m ( LvalueRef::bind((param ).clone()) , ) }    }  ).exp() ;
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_lognormal_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return ( { ({   { std_lognormal_distribution___param_type::s ( LvalueRef::bind((param ).clone()) , ) }    } * {   { std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , ) }    })  } + {   { std_lognormal_distribution___param_type::m ( LvalueRef::bind((param ).clone()) , ) }    }  ).exp() ;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_gamma_distribution___param_type {
    #[offset(0)]
    alpha_: f64,
    #[offset(8)]
    beta_: f64,
}
impl std_gamma_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut alpha: f64, mut beta: f64) {
        field!(this, alpha_).write(alpha);
        field!(this, beta_).write(beta);
    }
    pub fn alpha(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, alpha_).read();
    }
    pub fn beta(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, beta_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(48)]
pub struct std_gamma_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_gamma_distribution___param_type,
    #[offset(16)]
    #[byte_size(32)]
    normal_: std_normal_distribution_double_,
}
impl std_gamma_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut alpha: f64, mut beta: f64) {
        std_gamma_distribution___param_type::constructor_2(field_ptr!(this, param_), alpha, beta);
        std_normal_distribution_double_::constructor_1(field_ptr!(this, normal_));
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_gamma_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut alpha: f64 =
            if ({ std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) })
                < 1_f64
            {
                ({ std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) })
                    + 1_f64
            } else {
                { std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) }
            };
        let mut a1: f64 = alpha - (1_f64 / 3_f64);
        let mut a2: f64 = 1_f64 / (9_f64 * a1).sqrt();
        let mut u: f64 = 0_f64;
        let mut v: f64 = 0_f64;
        let mut n: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while
            || ((u > (1_f64 - ((((0.0331_f64 * n) * n) * n) * n)))
                && ((u).ln() > (((0.5_f64 * n) * n) + (a1 * ((1_f64 - v) + (v).ln())))))
        {
            __do_while = false;
            let mut __do_while = true;
            'loop_: while __do_while || (v <= 0_f64) {
                __do_while = false;
                n = {
                    std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
                };
                v = 1_f64 + (a2 * n);
            }
            v = (v * v) * v;
            u = { __canonical_76(LvalueRef::bind((g).clone())) };
        }
        if { alpha } == {
            { std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) }
        } {
            return { a1 * v } * {
                { std_gamma_distribution___param_type::beta(LvalueRef::bind((param).clone())) }
            };
        }
        let mut __do_while = true;
        'loop_: while __do_while || (u == 0_f64) {
            __do_while = false;
            u = { __canonical_76(LvalueRef::bind((g).clone())) };
        }
        return {
            ({
                ({
                    (u).powf(
                        1_f64
                            / ({
                                std_gamma_distribution___param_type::alpha(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }),
                    )
                } * { a1 })
            } * { v })
        } * {
            { std_gamma_distribution___param_type::beta(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_gamma_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut alpha: f64 =
            if ({ std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) })
                < 1_f64
            {
                ({ std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) })
                    + 1_f64
            } else {
                { std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) }
            };
        let mut a1: f64 = alpha - (1_f64 / 3_f64);
        let mut a2: f64 = 1_f64 / (9_f64 * a1).sqrt();
        let mut u: f64 = 0_f64;
        let mut v: f64 = 0_f64;
        let mut n: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while
            || ((u > (1_f64 - ((((0.0331_f64 * n) * n) * n) * n)))
                && ((u).ln() > (((0.5_f64 * n) * n) + (a1 * ((1_f64 - v) + (v).ln())))))
        {
            __do_while = false;
            let mut __do_while = true;
            'loop_: while __do_while || (v <= 0_f64) {
                __do_while = false;
                n = {
                    std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
                };
                v = 1_f64 + (a2 * n);
            }
            v = (v * v) * v;
            u = { __canonical_78(LvalueRef::bind((g).clone())) };
        }
        if { alpha } == {
            { std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) }
        } {
            return { a1 * v } * {
                { std_gamma_distribution___param_type::beta(LvalueRef::bind((param).clone())) }
            };
        }
        let mut __do_while = true;
        'loop_: while __do_while || (u == 0_f64) {
            __do_while = false;
            u = { __canonical_78(LvalueRef::bind((g).clone())) };
        }
        return {
            ({
                ({
                    (u).powf(
                        1_f64
                            / ({
                                std_gamma_distribution___param_type::alpha(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }),
                    )
                } * { a1 })
            } * { v })
        } * {
            { std_gamma_distribution___param_type::beta(LvalueRef::bind((param).clone())) }
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_gamma_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut alpha: f64 =
            if ({ std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) })
                < 1_f64
            {
                ({ std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) })
                    + 1_f64
            } else {
                { std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) }
            };
        let mut a1: f64 = alpha - (1_f64 / 3_f64);
        let mut a2: f64 = 1_f64 / (9_f64 * a1).sqrt();
        let mut u: f64 = 0_f64;
        let mut v: f64 = 0_f64;
        let mut n: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while
            || ((u > (1_f64 - ((((0.0331_f64 * n) * n) * n) * n)))
                && ((u).ln() > (((0.5_f64 * n) * n) + (a1 * ((1_f64 - v) + (v).ln())))))
        {
            __do_while = false;
            let mut __do_while = true;
            'loop_: while __do_while || (v <= 0_f64) {
                __do_while = false;
                n = {
                    std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
                };
                v = 1_f64 + (a2 * n);
            }
            v = (v * v) * v;
            u = { __canonical_80(LvalueRef::bind((g).clone())) };
        }
        if { alpha } == {
            { std_gamma_distribution___param_type::alpha(LvalueRef::bind((param).clone())) }
        } {
            return { a1 * v } * {
                { std_gamma_distribution___param_type::beta(LvalueRef::bind((param).clone())) }
            };
        }
        let mut __do_while = true;
        'loop_: while __do_while || (u == 0_f64) {
            __do_while = false;
            u = { __canonical_80(LvalueRef::bind((g).clone())) };
        }
        return {
            ({
                ({
                    (u).powf(
                        1_f64
                            / ({
                                std_gamma_distribution___param_type::alpha(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }),
                    )
                } * { a1 })
            } * { v })
        } * {
            { std_gamma_distribution___param_type::beta(LvalueRef::bind((param).clone())) }
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_chi_squared_distribution___param_type {
    #[offset(0)]
    n_: f64,
}
impl std_chi_squared_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut n: f64) {
        field!(this, n_).write(n);
    }
    pub fn n(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, n_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(56)]
pub struct std_chi_squared_distribution_double_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_chi_squared_distribution___param_type,
    #[offset(8)]
    #[byte_size(48)]
    gamma_: std_gamma_distribution_double_,
}
impl std_chi_squared_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut n: f64) {
        {
            temporary!(__tmp_6: Value<std_chi_squared_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_chi_squared_distribution_double_::constructor_3(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_6,
                    std_chi_squared_distribution___param_type::constructor_2(
                        __tmp_6.as_pointer(),
                        n
                    )
                )),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) {
        let param = param.const_cast();
        field!(this, param_).write(param.read());
        std_gamma_distribution_double_::constructor_2(
            field_ptr!(this, gamma_),
            ({ std_chi_squared_distribution___param_type::n(LvalueRef::bind((param).clone())) })
                / 2_f64,
            1_f64,
        );
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_chi_squared_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_chi_squared_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_chi_squared_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            temporary!(__tmp_7: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            2_f64
                * ({
                    let __object = field_ptr!(this, gamma_);
                    temporary!(
                        __tmp_7,
                        std_gamma_distribution___param_type::constructor_2(
                            __tmp_7.as_pointer(),
                            ({
                                std_chi_squared_distribution___param_type::n(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }) / 2_f64,
                            1_f64
                        )
                    );
                    std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_7.as_pointer() ) , )
                })
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            temporary!(__tmp_8: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            2_f64
                * ({
                    let __object = field_ptr!(this, gamma_);
                    temporary!(
                        __tmp_8,
                        std_gamma_distribution___param_type::constructor_2(
                            __tmp_8.as_pointer(),
                            ({
                                std_chi_squared_distribution___param_type::n(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }) / 2_f64,
                            1_f64
                        )
                    );
                    std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_8.as_pointer() ) , )
                })
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_chi_squared_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            temporary!(__tmp_9: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            2_f64
                * ({
                    let __object = field_ptr!(this, gamma_);
                    temporary!(
                        __tmp_9,
                        std_gamma_distribution___param_type::constructor_2(
                            __tmp_9.as_pointer(),
                            ({
                                std_chi_squared_distribution___param_type::n(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }) / 2_f64,
                            1_f64
                        )
                    );
                    std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_9.as_pointer() ) , )
                })
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cauchy_distribution___param_type {
    #[offset(0)]
    a_: f64,
    #[offset(8)]
    b_: f64,
}
impl std_cauchy_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_cauchy_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_cauchy_distribution___param_type,
}
impl std_cauchy_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        std_cauchy_distribution___param_type::constructor_2(field_ptr!(this, param_), a, b);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_cauchy_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_cauchy_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_cauchy_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_cauchy_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut u: f64 = { __canonical_76(LvalueRef::bind((g).clone())) };
        'loop_: while u == 0.5_f64 {
            u = { __canonical_76(LvalueRef::bind((g).clone())) };
        }
        return { { std_cauchy_distribution___param_type::a(LvalueRef::bind((param).clone())) } }
            + {
                ({ { std_cauchy_distribution___param_type::b(LvalueRef::bind((param).clone())) } }
                    * { (3.141592653589793_f64 * u).tan() })
            };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_cauchy_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut u: f64 = { __canonical_78(LvalueRef::bind((g).clone())) };
        'loop_: while u == 0.5_f64 {
            u = { __canonical_78(LvalueRef::bind((g).clone())) };
        }
        return { { std_cauchy_distribution___param_type::a(LvalueRef::bind((param).clone())) } }
            + {
                ({ { std_cauchy_distribution___param_type::b(LvalueRef::bind((param).clone())) } }
                    * { (3.141592653589793_f64 * u).tan() })
            };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_cauchy_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut u: f64 = { __canonical_80(LvalueRef::bind((g).clone())) };
        'loop_: while u == 0.5_f64 {
            u = { __canonical_80(LvalueRef::bind((g).clone())) };
        }
        return { { std_cauchy_distribution___param_type::a(LvalueRef::bind((param).clone())) } }
            + {
                ({ { std_cauchy_distribution___param_type::b(LvalueRef::bind((param).clone())) } }
                    * { (3.141592653589793_f64 * u).tan() })
            };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_fisher_f_distribution___param_type {
    #[offset(0)]
    m_: f64,
    #[offset(8)]
    n_: f64,
}
impl std_fisher_f_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut m: f64, mut n: f64) {
        field!(this, m_).write(m);
        field!(this, n_).write(n);
    }
    pub fn m(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, m_).read();
    }
    pub fn n(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, n_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(112)]
pub struct std_fisher_f_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_fisher_f_distribution___param_type,
    #[offset(16)]
    #[byte_size(48)]
    x_: std_gamma_distribution_double_,
    #[offset(64)]
    #[byte_size(48)]
    y_: std_gamma_distribution_double_,
}
impl std_fisher_f_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut m: f64, mut n: f64) {
        {
            temporary!(__tmp_10: Value<std_fisher_f_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_fisher_f_distribution_double_::constructor_3(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_10,
                    std_fisher_f_distribution___param_type::constructor_2(
                        __tmp_10.as_pointer(),
                        m,
                        n
                    )
                )),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) {
        let param = param.const_cast();
        field!(this, param_).write(param.read());
        std_gamma_distribution_double_::constructor_2(
            field_ptr!(this, x_),
            ({ std_fisher_f_distribution___param_type::m(LvalueRef::bind((param).clone())) })
                / 2_f64,
            1_f64,
        );
        std_gamma_distribution_double_::constructor_2(
            field_ptr!(this, y_),
            ({ std_fisher_f_distribution___param_type::n(LvalueRef::bind((param).clone())) })
                / 2_f64,
            1_f64,
        );
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_fisher_f_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_fisher_f_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_fisher_f_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut x: f64 = {
            temporary!(__tmp_11: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, x_);
                temporary!(
                    __tmp_11,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_11.as_pointer(),
                        ({
                            std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_11.as_pointer() ) , )
            }
        };
        let mut y: f64 = {
            temporary!(__tmp_12: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, y_);
                temporary!(
                    __tmp_12,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_12.as_pointer(),
                        ({
                            std_fisher_f_distribution___param_type::n(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_12.as_pointer() ) , )
            }
        };
        return {
            ({ x } * {
                { std_fisher_f_distribution___param_type::n(LvalueRef::bind((param).clone())) }
            })
        } / {
            ({ y } * {
                { std_fisher_f_distribution___param_type::m(LvalueRef::bind((param).clone())) }
            })
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut x: f64 = {
            temporary!(__tmp_13: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, x_);
                temporary!(
                    __tmp_13,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_13.as_pointer(),
                        ({
                            std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_13.as_pointer() ) , )
            }
        };
        let mut y: f64 = {
            temporary!(__tmp_14: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, y_);
                temporary!(
                    __tmp_14,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_14.as_pointer(),
                        ({
                            std_fisher_f_distribution___param_type::n(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_14.as_pointer() ) , )
            }
        };
        return {
            ({ x } * {
                { std_fisher_f_distribution___param_type::n(LvalueRef::bind((param).clone())) }
            })
        } / {
            ({ y } * {
                { std_fisher_f_distribution___param_type::m(LvalueRef::bind((param).clone())) }
            })
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_fisher_f_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut x: f64 = {
            temporary!(__tmp_15: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, x_);
                temporary!(
                    __tmp_15,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_15.as_pointer(),
                        ({
                            std_fisher_f_distribution___param_type::m(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_15.as_pointer() ) , )
            }
        };
        let mut y: f64 = {
            temporary!(__tmp_16: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, y_);
                temporary!(
                    __tmp_16,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_16.as_pointer(),
                        ({
                            std_fisher_f_distribution___param_type::n(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        1_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_16.as_pointer() ) , )
            }
        };
        return {
            ({ x } * {
                { std_fisher_f_distribution___param_type::n(LvalueRef::bind((param).clone())) }
            })
        } / {
            ({ y } * {
                { std_fisher_f_distribution___param_type::m(LvalueRef::bind((param).clone())) }
            })
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_student_t_distribution___param_type {
    #[offset(0)]
    n_: f64,
}
impl std_student_t_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut n: f64) {
        field!(this, n_).write(n);
    }
    pub fn n(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, n_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(88)]
pub struct std_student_t_distribution_double_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_student_t_distribution___param_type,
    #[offset(8)]
    #[byte_size(32)]
    normal_: std_normal_distribution_double_,
    #[offset(40)]
    #[byte_size(48)]
    gamma_: std_gamma_distribution_double_,
}
impl std_student_t_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut n: f64) {
        {
            temporary!(__tmp_17: Value<std_student_t_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_student_t_distribution_double_::constructor_3(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_17,
                    std_student_t_distribution___param_type::constructor_2(
                        __tmp_17.as_pointer(),
                        n
                    )
                )),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) {
        let param = param.const_cast();
        field!(this, param_).write(param.read());
        std_normal_distribution_double_::constructor_1(field_ptr!(this, normal_));
        std_gamma_distribution_double_::constructor_2(
            field_ptr!(this, gamma_),
            ({ std_student_t_distribution___param_type::n(LvalueRef::bind((param).clone())) })
                / 2_f64,
            2_f64,
        );
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_student_t_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_student_t_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_student_t_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut x: f64 = {
            std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
        };
        let mut y: f64 = {
            temporary!(__tmp_18: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, gamma_);
                temporary!(
                    __tmp_18,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_18.as_pointer(),
                        ({
                            std_student_t_distribution___param_type::n(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        2_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_18.as_pointer() ) , )
            }
        };
        return { x } * {
            ({ { std_student_t_distribution___param_type::n(LvalueRef::bind((param).clone())) } }
                / { y })
            .sqrt()
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut x: f64 = {
            std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
        };
        let mut y: f64 = {
            temporary!(__tmp_19: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, gamma_);
                temporary!(
                    __tmp_19,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_19.as_pointer(),
                        ({
                            std_student_t_distribution___param_type::n(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        2_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_19.as_pointer() ) , )
            }
        };
        return { x } * {
            ({ { std_student_t_distribution___param_type::n(LvalueRef::bind((param).clone())) } }
                / { y })
            .sqrt()
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_student_t_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut x: f64 = {
            std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
        };
        let mut y: f64 = {
            temporary!(__tmp_20: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, gamma_);
                temporary!(
                    __tmp_20,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_20.as_pointer(),
                        ({
                            std_student_t_distribution___param_type::n(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) / 2_f64,
                        2_f64
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_20.as_pointer() ) , )
            }
        };
        return { x } * {
            ({ { std_student_t_distribution___param_type::n(LvalueRef::bind((param).clone())) } }
                / { y })
            .sqrt()
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_weibull_distribution___param_type {
    #[offset(0)]
    a_: f64,
    #[offset(8)]
    b_: f64,
}
impl std_weibull_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_weibull_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_weibull_distribution___param_type,
}
impl std_weibull_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        std_weibull_distribution___param_type::constructor_2(field_ptr!(this, param_), a, b);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_weibull_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_weibull_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_weibull_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_weibull_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { { std_weibull_distribution___param_type::b(LvalueRef::bind((param).clone())) } }
            * {
                (-(1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln()).powf(
                    1_f64
                        / ({
                            std_weibull_distribution___param_type::a(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }),
                )
            };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_weibull_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { { std_weibull_distribution___param_type::b(LvalueRef::bind((param).clone())) } }
            * {
                (-(1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln()).powf(
                    1_f64
                        / ({
                            std_weibull_distribution___param_type::a(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }),
                )
            };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_weibull_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return { { std_weibull_distribution___param_type::b(LvalueRef::bind((param).clone())) } }
            * {
                (-(1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln()).powf(
                    1_f64
                        / ({
                            std_weibull_distribution___param_type::a(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }),
                )
            };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_extreme_value_distribution___param_type {
    #[offset(0)]
    a_: f64,
    #[offset(8)]
    b_: f64,
}
impl std_extreme_value_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        field!(this, a_).write(a);
        field!(this, b_).write(b);
    }
    pub fn a(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, a_).read();
    }
    pub fn b(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, b_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_extreme_value_distribution_double_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_extreme_value_distribution___param_type,
}
impl std_extreme_value_distribution_double_ {
    pub fn constructor_2(this: Ptr<Self>, mut a: f64, mut b: f64) {
        std_extreme_value_distribution___param_type::constructor_2(field_ptr!(this, param_), a, b);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_extreme_value_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_extreme_value_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_extreme_value_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_extreme_value_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            { std_extreme_value_distribution___param_type::a(LvalueRef::bind((param).clone())) }
        } - {
            ({
                { std_extreme_value_distribution___param_type::b(LvalueRef::bind((param).clone())) }
            } * { (-(1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln()).ln() })
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_extreme_value_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            { std_extreme_value_distribution___param_type::a(LvalueRef::bind((param).clone())) }
        } - {
            ({
                { std_extreme_value_distribution___param_type::b(LvalueRef::bind((param).clone())) }
            } * { (-(1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln()).ln() })
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_extreme_value_distribution___param_type>>,
    ) -> f64 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        return {
            { std_extreme_value_distribution___param_type::a(LvalueRef::bind((param).clone())) }
        } - {
            ({
                { std_extreme_value_distribution___param_type::b(LvalueRef::bind((param).clone())) }
            } * { (-(1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln()).ln() })
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_geometric_distribution___param_type {
    #[offset(0)]
    p_: f64,
}
impl std_geometric_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut p: f64) {
        field!(this, p_).write(p);
    }
    pub fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, p_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_geometric_distribution_int_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_geometric_distribution___param_type,
}
impl std_geometric_distribution_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut p: f64) {
        std_geometric_distribution___param_type::constructor_2(field_ptr!(this, param_), p);
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_geometric_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_geometric_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_geometric_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_geometric_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut naf: f64 = (1_f64 - (2.220446049250313e-16_f64 as f64)) / 2_f64;
        let mut end: f64 = ((<i32>::MAX) as f64) + naf;
        let mut result: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while || (result >= end) {
            __do_while = false;
            result = ({ (1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln() } / {
                (1_f64
                    - ({
                        std_geometric_distribution___param_type::p(LvalueRef::bind((param).clone()))
                    }))
                .ln()
            })
            .floor();
        }
        return (result + naf) as i32;
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_geometric_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut naf: f64 = (1_f64 - (2.220446049250313e-16_f64 as f64)) / 2_f64;
        let mut end: f64 = ((<i32>::MAX) as f64) + naf;
        let mut result: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while || (result >= end) {
            __do_while = false;
            result = ({ (1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln() } / {
                (1_f64
                    - ({
                        std_geometric_distribution___param_type::p(LvalueRef::bind((param).clone()))
                    }))
                .ln()
            })
            .floor();
        }
        return (result + naf) as i32;
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_geometric_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut naf: f64 = (1_f64 - (2.220446049250313e-16_f64 as f64)) / 2_f64;
        let mut end: f64 = ((<i32>::MAX) as f64) + naf;
        let mut result: f64 = 0_f64;
        let mut __do_while = true;
        'loop_: while __do_while || (result >= end) {
            __do_while = false;
            result = ({ (1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln() } / {
                (1_f64
                    - ({
                        std_geometric_distribution___param_type::p(LvalueRef::bind((param).clone()))
                    }))
                .ln()
            })
            .floor();
        }
        return (result + naf) as i32;
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(8)]
pub struct std_poisson_distribution___param_type {
    #[offset(0)]
    mean_: f64,
}
impl std_poisson_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut mean: f64) {
        field!(this, mean_).write(mean);
    }
    pub fn mean(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, mean_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(40)]
pub struct std_poisson_distribution_int_ {
    #[offset(0)]
    #[byte_size(8)]
    param_: std_poisson_distribution___param_type,
    #[offset(8)]
    #[byte_size(32)]
    normal_: std_normal_distribution_double_,
}
impl std_poisson_distribution_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut mean: f64) {
        std_poisson_distribution___param_type::constructor_2(field_ptr!(this, param_), mean);
        std_normal_distribution_double_::constructor_1(field_ptr!(this, normal_));
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_poisson_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_poisson_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_poisson_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_poisson_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut mean: f64 =
            { std_poisson_distribution___param_type::mean(LvalueRef::bind((param).clone())) };
        if mean < 12_f64 {
            let mut end: f64 = (-mean).exp();
            let mut count: i32 = 0;
            let mut product: f64 = { __canonical_76(LvalueRef::bind((g).clone())) };
            'loop_: while product > end {
                product *= { __canonical_76(LvalueRef::bind((g).clone())) };
                count.prefix_inc();
            }
            return count;
        }
        let mut m: f64 = (mean).floor();
        let mut pi_4: f64 = 0.7853981633974483_f64;
        let mut sm: f64 = (m).sqrt();
        let mut dx: f64 = ((2_f64 * m) * ((32_f64 * m) / pi_4).ln()).sqrt();
        let mut d: f64 = ((6_f64).max((m).min(dx))).round();
        let mut cx: f64 = (2_f64 * m) + d;
        let mut scx: f64 = (cx / 2_f64).sqrt();
        let mut inverse_cx: f64 = 1_f64 / cx;
        let mut c1: f64 = sm * 1.2533141373155003_f64;
        let mut c2: f64 = ((pi_4 * cx).sqrt() * (inverse_cx).exp()) + c1;
        let mut c3: f64 = c2 + 1_f64;
        let mut c4: f64 = c3 + 1_f64;
        let mut inverse_78: f64 = 0.01282051282051282_f64;
        let mut c5: f64 = c4 + (inverse_78).exp();
        let mut c: f64 =
            (((2_f64 * cx) * ((-d * inverse_cx) * (1_f64 + (d / 2_f64))).exp()) / d) + c5;
        let mut naf: f64 = (1_f64 - (2.220446049250313e-16_f64 as f64)) / 2_f64;
        let mut end: f64 = ((<i32>::MAX) as f64) + naf;
        'loop_: while true {
            let mut u: f64 = { c } * { { __canonical_76(LvalueRef::bind((g).clone())) } };
            let mut e: f64 = -(1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln();
            let mut w: f64 = 0_f64;
            let mut x: f64 = 0_f64;
            if u <= c1 {
                let mut n: f64 = {
                    std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
                };
                x = ((-(n).abs() * sm) - 1_f64).floor();
                w = (-n * n) / 2_f64;
                if x < -m {
                    continue 'loop_;
                }
            } else if u <= c2 {
                let mut y: f64 = 1_f64
                    + ({
                        (  { std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , ) }   ).abs()
                    } * { scx });
                x = (y).ceil();
                w = (y * (2_f64 - y)) * inverse_cx;
                if x > d {
                    continue 'loop_;
                }
            } else if u <= c3 {
                x = -1_i32 as f64;
            } else if u <= c4 {
                x = 0_f64;
            } else if u <= c5 {
                x = 1_f64;
                w = inverse_78;
            } else {
                let mut v: f64 = -(1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln();
                let mut y: f64 = d + (((v * 2_f64) * cx) / d);
                x = (y).ceil();
                w = (-d * inverse_cx) * (1_f64 + (y / 2_f64));
            }
            if (((w - e) - (x * (mean).ln()))
                <= (libcc2rs::math::lgamma(m + 1_f64) - libcc2rs::math::lgamma((x + m) + 1_f64)))
                && ((x + m) < end)
            {
                return ((x + m) + naf) as i32;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_poisson_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut mean: f64 =
            { std_poisson_distribution___param_type::mean(LvalueRef::bind((param).clone())) };
        if mean < 12_f64 {
            let mut end: f64 = (-mean).exp();
            let mut count: i32 = 0;
            let mut product: f64 = { __canonical_78(LvalueRef::bind((g).clone())) };
            'loop_: while product > end {
                product *= { __canonical_78(LvalueRef::bind((g).clone())) };
                count.prefix_inc();
            }
            return count;
        }
        let mut m: f64 = (mean).floor();
        let mut pi_4: f64 = 0.7853981633974483_f64;
        let mut sm: f64 = (m).sqrt();
        let mut dx: f64 = ((2_f64 * m) * ((32_f64 * m) / pi_4).ln()).sqrt();
        let mut d: f64 = ((6_f64).max((m).min(dx))).round();
        let mut cx: f64 = (2_f64 * m) + d;
        let mut scx: f64 = (cx / 2_f64).sqrt();
        let mut inverse_cx: f64 = 1_f64 / cx;
        let mut c1: f64 = sm * 1.2533141373155003_f64;
        let mut c2: f64 = ((pi_4 * cx).sqrt() * (inverse_cx).exp()) + c1;
        let mut c3: f64 = c2 + 1_f64;
        let mut c4: f64 = c3 + 1_f64;
        let mut inverse_78: f64 = 0.01282051282051282_f64;
        let mut c5: f64 = c4 + (inverse_78).exp();
        let mut c: f64 =
            (((2_f64 * cx) * ((-d * inverse_cx) * (1_f64 + (d / 2_f64))).exp()) / d) + c5;
        let mut naf: f64 = (1_f64 - (2.220446049250313e-16_f64 as f64)) / 2_f64;
        let mut end: f64 = ((<i32>::MAX) as f64) + naf;
        'loop_: while true {
            let mut u: f64 = { c } * { { __canonical_78(LvalueRef::bind((g).clone())) } };
            let mut e: f64 = -(1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln();
            let mut w: f64 = 0_f64;
            let mut x: f64 = 0_f64;
            if u <= c1 {
                let mut n: f64 = {
                    std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
                };
                x = ((-(n).abs() * sm) - 1_f64).floor();
                w = (-n * n) / 2_f64;
                if x < -m {
                    continue 'loop_;
                }
            } else if u <= c2 {
                let mut y: f64 = 1_f64
                    + ({
                        (  { std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , ) }   ).abs()
                    } * { scx });
                x = (y).ceil();
                w = (y * (2_f64 - y)) * inverse_cx;
                if x > d {
                    continue 'loop_;
                }
            } else if u <= c3 {
                x = -1_i32 as f64;
            } else if u <= c4 {
                x = 0_f64;
            } else if u <= c5 {
                x = 1_f64;
                w = inverse_78;
            } else {
                let mut v: f64 = -(1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln();
                let mut y: f64 = d + (((v * 2_f64) * cx) / d);
                x = (y).ceil();
                w = (-d * inverse_cx) * (1_f64 + (y / 2_f64));
            }
            if (((w - e) - (x * (mean).ln()))
                <= (libcc2rs::math::lgamma(m + 1_f64) - libcc2rs::math::lgamma((x + m) + 1_f64)))
                && ((x + m) < end)
            {
                return ((x + m) + naf) as i32;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_poisson_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut mean: f64 =
            { std_poisson_distribution___param_type::mean(LvalueRef::bind((param).clone())) };
        if mean < 12_f64 {
            let mut end: f64 = (-mean).exp();
            let mut count: i32 = 0;
            let mut product: f64 = { __canonical_80(LvalueRef::bind((g).clone())) };
            'loop_: while product > end {
                product *= { __canonical_80(LvalueRef::bind((g).clone())) };
                count.prefix_inc();
            }
            return count;
        }
        let mut m: f64 = (mean).floor();
        let mut pi_4: f64 = 0.7853981633974483_f64;
        let mut sm: f64 = (m).sqrt();
        let mut dx: f64 = ((2_f64 * m) * ((32_f64 * m) / pi_4).ln()).sqrt();
        let mut d: f64 = ((6_f64).max((m).min(dx))).round();
        let mut cx: f64 = (2_f64 * m) + d;
        let mut scx: f64 = (cx / 2_f64).sqrt();
        let mut inverse_cx: f64 = 1_f64 / cx;
        let mut c1: f64 = sm * 1.2533141373155003_f64;
        let mut c2: f64 = ((pi_4 * cx).sqrt() * (inverse_cx).exp()) + c1;
        let mut c3: f64 = c2 + 1_f64;
        let mut c4: f64 = c3 + 1_f64;
        let mut inverse_78: f64 = 0.01282051282051282_f64;
        let mut c5: f64 = c4 + (inverse_78).exp();
        let mut c: f64 =
            (((2_f64 * cx) * ((-d * inverse_cx) * (1_f64 + (d / 2_f64))).exp()) / d) + c5;
        let mut naf: f64 = (1_f64 - (2.220446049250313e-16_f64 as f64)) / 2_f64;
        let mut end: f64 = ((<i32>::MAX) as f64) + naf;
        'loop_: while true {
            let mut u: f64 = { c } * { { __canonical_80(LvalueRef::bind((g).clone())) } };
            let mut e: f64 = -(1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln();
            let mut w: f64 = 0_f64;
            let mut x: f64 = 0_f64;
            if u <= c1 {
                let mut n: f64 = {
                    std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , )
                };
                x = ((-(n).abs() * sm) - 1_f64).floor();
                w = (-n * n) / 2_f64;
                if x < -m {
                    continue 'loop_;
                }
            } else if u <= c2 {
                let mut y: f64 = 1_f64
                    + ({
                        (  { std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(field_ptr!(this , normal_) ) , LvalueRef ::bind ( (g ).clone() ) , ) }   ).abs()
                    } * { scx });
                x = (y).ceil();
                w = (y * (2_f64 - y)) * inverse_cx;
                if x > d {
                    continue 'loop_;
                }
            } else if u <= c3 {
                x = -1_i32 as f64;
            } else if u <= c4 {
                x = 0_f64;
            } else if u <= c5 {
                x = 1_f64;
                w = inverse_78;
            } else {
                let mut v: f64 = -(1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln();
                let mut y: f64 = d + (((v * 2_f64) * cx) / d);
                x = (y).ceil();
                w = (-d * inverse_cx) * (1_f64 + (y / 2_f64));
            }
            if (((w - e) - (x * (mean).ln()))
                <= (libcc2rs::math::lgamma(m + 1_f64) - libcc2rs::math::lgamma((x + m) + 1_f64)))
                && ((x + m) < end)
            {
                return ((x + m) + naf) as i32;
            }
        }
        panic!("ub: non-void function does not return a value")
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_binomial_distribution___param_type {
    #[offset(0)]
    t_: i32,
    #[offset(8)]
    p_: f64,
}
impl std_binomial_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut t: i32, mut p: f64) {
        field!(this, t_).write(t);
        field!(this, p_).write(p);
    }
    pub fn t(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, t_).read();
    }
    pub fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, p_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_binomial_distribution_int_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_binomial_distribution___param_type,
}
impl std_binomial_distribution_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut t: i32, mut p: f64) {
        std_binomial_distribution___param_type::constructor_2(field_ptr!(this, param_), t, p);
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_binomial_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut p: f64 =
            if ({ std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) })
                <= 0.5_f64
            {
                { std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) }
            } else {
                1_f64
                    - ({
                        std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone()))
                    })
            };
        let mut end: f64 = -(1_f64 - p).ln();
        let mut count: i32 = 0;
        let mut sum: f64 = 0_f64;
        'loop_: while { count } != {
            { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) }
        } {
            sum += { -(1_f64 - ({ __canonical_76(LvalueRef::bind((g).clone())) })).ln() } / {
                ({
                    { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) }
                } - { count }) as f64
            };
            if sum > end {
                break;
            }
            count.prefix_inc();
        }
        return if { p } == {
            { std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) }
        } {
            count
        } else {
            ({ { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) } }
                - { count })
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut p: f64 =
            if ({ std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) })
                <= 0.5_f64
            {
                { std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) }
            } else {
                1_f64
                    - ({
                        std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone()))
                    })
            };
        let mut end: f64 = -(1_f64 - p).ln();
        let mut count: i32 = 0;
        let mut sum: f64 = 0_f64;
        'loop_: while { count } != {
            { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) }
        } {
            sum += { -(1_f64 - ({ __canonical_78(LvalueRef::bind((g).clone())) })).ln() } / {
                ({
                    { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) }
                } - { count }) as f64
            };
            if sum > end {
                break;
            }
            count.prefix_inc();
        }
        return if { p } == {
            { std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) }
        } {
            count
        } else {
            ({ { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) } }
                - { count })
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut p: f64 =
            if ({ std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) })
                <= 0.5_f64
            {
                { std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) }
            } else {
                1_f64
                    - ({
                        std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone()))
                    })
            };
        let mut end: f64 = -(1_f64 - p).ln();
        let mut count: i32 = 0;
        let mut sum: f64 = 0_f64;
        'loop_: while { count } != {
            { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) }
        } {
            sum += { -(1_f64 - ({ __canonical_80(LvalueRef::bind((g).clone())) })).ln() } / {
                ({
                    { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) }
                } - { count }) as f64
            };
            if sum > end {
                break;
            }
            count.prefix_inc();
        }
        return if { p } == {
            { std_binomial_distribution___param_type::p(LvalueRef::bind((param).clone())) }
        } {
            count
        } else {
            ({ { std_binomial_distribution___param_type::t(LvalueRef::bind((param).clone())) } }
                - { count })
        };
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(16)]
pub struct std_negative_binomial_distribution___param_type {
    #[offset(0)]
    k_: i32,
    #[offset(8)]
    p_: f64,
}
impl std_negative_binomial_distribution___param_type {
    pub fn constructor_2(this: Ptr<Self>, mut k: i32, mut p: f64) {
        field!(this, k_).write(k);
        field!(this, p_).write(p);
    }
    pub fn k(this: LvalueRef<Const<Self>>) -> i32 {
        let this = this.const_cast();
        return field!(this, k_).read();
    }
    pub fn p(this: LvalueRef<Const<Self>>) -> f64 {
        let this = this.const_cast();
        return field!(this, p_).read();
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Copy, Clone, CppRecord, VaArg, TriviallyCopyable)]
#[byte_size(64)]
pub struct std_negative_binomial_distribution_int_ {
    #[offset(0)]
    #[byte_size(16)]
    param_: std_negative_binomial_distribution___param_type,
    #[offset(16)]
    #[byte_size(48)]
    gamma_: std_gamma_distribution_double_,
}
impl std_negative_binomial_distribution_int_ {
    pub fn constructor_2(this: Ptr<Self>, mut k: i32, mut p: f64) {
        {
            temporary!(__tmp_21: Value<std_negative_binomial_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_negative_binomial_distribution_int_::constructor_3(
                this.clone(),
                LvalueRef::bind(temporary!(
                    __tmp_21,
                    std_negative_binomial_distribution___param_type::constructor_2(
                        __tmp_21.as_pointer(),
                        k,
                        p
                    )
                )),
            )
        };
    }
    pub fn constructor_3(
        this: Ptr<Self>,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) {
        let param = param.const_cast();
        field!(this, param_).write(param.read());
        std_gamma_distribution_double_::constructor_2(
            field_ptr!(this, gamma_),
            ({
                std_negative_binomial_distribution___param_type::k(LvalueRef::bind((param).clone()))
            }) as f64,
            (1_f64
                - ({
                    std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                        (param).clone(),
                    ))
                }))
                / ({
                    std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                        (param).clone(),
                    ))
                }),
        );
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_negative_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_negative_binomial_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_negative_binomial_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut mean: f64 = {
            temporary!(__tmp_22: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, gamma_);
                temporary!(
                    __tmp_22,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_22.as_pointer(),
                        ({
                            std_negative_binomial_distribution___param_type::k(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) as f64,
                        (1_f64
                            - ({
                                std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }))
                            / ({
                                std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            })
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_22.as_pointer() ) , )
            }
        };
        object!(poisson, std_poisson_distribution_int_::constructor_2(mean));
        return {
            std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(poisson .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut mean: f64 = {
            temporary!(__tmp_23: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, gamma_);
                temporary!(
                    __tmp_23,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_23.as_pointer(),
                        ({
                            std_negative_binomial_distribution___param_type::k(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) as f64,
                        (1_f64
                            - ({
                                std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }))
                            / ({
                                std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            })
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_23.as_pointer() ) , )
            }
        };
        object!(poisson, std_poisson_distribution_int_::constructor_2(mean));
        return {
            std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(poisson .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_negative_binomial_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let mut mean: f64 = {
            temporary!(__tmp_24: Value<std_gamma_distribution___param_type > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            {
                let __object = field_ptr!(this, gamma_);
                temporary!(
                    __tmp_24,
                    std_gamma_distribution___param_type::constructor_2(
                        __tmp_24.as_pointer(),
                        ({
                            std_negative_binomial_distribution___param_type::k(LvalueRef::bind(
                                (param).clone(),
                            ))
                        }) as f64,
                        (1_f64
                            - ({
                                std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            }))
                            / ({
                                std_negative_binomial_distribution___param_type::p(LvalueRef::bind(
                                    (param).clone(),
                                ))
                            })
                    )
                );
                std_gamma_distribution_double_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(__object) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( __tmp_24.as_pointer() ) , )
            }
        };
        object!(poisson, std_poisson_distribution_int_::constructor_2(mean));
        return {
            std_poisson_distribution_int_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(poisson .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
        };
    }
}
impl std_discrete_distribution___param_type {
    pub fn constructor_2_1(this: Ptr<Self>, mut first: Ptr<f64>, mut last: Ptr<f64>) {
        CxxVector::construct(field_ptr!(this, weights_), ());
        CxxVector::construct(field_ptr!(this, sums_), ());
        'loop_: while { (first).clone() } != { (last).clone() } {
            'for_body: {
                CxxVector::push_back((field_ptr!(this, weights_)).bind_lvalue(), first.read());
            }
            first.prefix_inc();
        }
        ({ std_discrete_distribution___param_type::__initialize(LvalueRef::bind(this.clone())) });
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_discrete_distribution___param_type {
    #[offset(0)]
    #[byte_size(24)]
    weights_: CxxVector<f64>,
    #[offset(24)]
    #[byte_size(24)]
    sums_: CxxVector<f64>,
}
impl std_discrete_distribution___param_type {
    pub fn constructor_3(this: Ptr<Self>, weights: ParameterObject<CxxInitializerList<f64>>) {
        let weights = weights.as_pointer();
        std_discrete_distribution___param_type::constructor_2_1(
            this.clone(),
            { (*weights.upgrade().deref()).begin() },
            { (*weights.upgrade().deref()).end() },
        );
    }
    pub fn __sums(this: LvalueRef<Const<Self>>) -> LvalueRef<Const<CxxVector<f64>>> {
        let this = this.const_cast();
        return LvalueRef::bind(field_ptr!(this, sums_));
    }
    fn __initialize(this: LvalueRef<Self>) {
        let this = this.as_pointer();
        if ((*this.upgrade().deref()).weights_).size() < 2_usize {
            CxxVector::clear((field_ptr!(this, weights_)).bind_lvalue());
            return;
        }
        let mut total: f64 = 0_f64;
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).weights_).size() {
                'for_body: {
                    total += ({ ((*this.upgrade().deref()).weights_).element(i) }).read();
                }
                i.prefix_inc();
            }
        }
        let mut sum: f64 = 0_f64;
        {
            let mut i: usize = 0_usize;
            'loop_: while i < ((*this.upgrade().deref()).weights_).size() {
                'for_body: {
                    let __rhs = total;
                    {
                        ({ ((*this.upgrade().deref()).weights_).element(i) })
                            .with_mut(|__v| *__v = *__v / __rhs)
                    };
                    sum += ({ ((*this.upgrade().deref()).weights_).element(i) }).read();
                    CxxVector::push_back((field_ptr!(this, sums_)).bind_lvalue(), sum);
                }
                i.prefix_inc();
            }
        }
        ({
            ((*this.upgrade().deref()).sums_)
                .element({ (((*this.upgrade().deref()).sums_).size()).wrapping_sub(1_usize) })
        })
        .write(1_f64);
    }
    pub fn constructor_7(this: Ptr<Self>, _a0: RvalueRef<std_discrete_distribution___param_type>) {
        let _a0 = _a0.as_pointer();
        CxxVector::construct(
            field_ptr!(this, weights_),
            ((field_ptr!(_a0, weights_)).bind_rvalue(),),
        );
        CxxVector::construct(
            field_ptr!(this, sums_),
            ((field_ptr!(_a0, sums_)).bind_rvalue(),),
        );
    }
}
#[derive(TypeTraits)]
#[is_nothrow_move_constructible]
#[is_copy_constructible]
#[derive(Clone, CppRecord, VaArg, Destructible, Memberwise)]
#[memberwise(copy_assign, move_assign)]
#[byte_size(48)]
pub struct std_discrete_distribution_int_ {
    #[offset(0)]
    #[byte_size(48)]
    param_: std_discrete_distribution___param_type,
}
impl std_discrete_distribution_int_ {
    pub fn constructor_3(this: Ptr<Self>, weights: ParameterObject<CxxInitializerList<f64>>) {
        let weights = weights.as_pointer();
        {
            temporary!(__tmp_25: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
            std_discrete_distribution___param_type::constructor_3(
                field_ptr!(this, param_),
                ParameterObject::bind(temporary!(
                    __tmp_25 = Rc::new(RefCell::new((*weights.upgrade().deref()).clone()))
                )),
            )
        };
    }
    pub fn constructor_8(this: Ptr<Self>, _a0: RvalueRef<std_discrete_distribution_int_>) {
        let _a0 = _a0.as_pointer();
        std_discrete_distribution___param_type::constructor_7(
            field_ptr!(this, param_),
            RvalueRef::bind(field_ptr!(_a0, param_)),
        );
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_discrete_distribution_int_ :: operator_call_13_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_discrete_distribution_int_ :: operator_call_13_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        return {
            std_discrete_distribution_int_ :: operator_call_13_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((  this   ).clone()) , LvalueRef ::bind ( (g ).clone() ) , LvalueRef ::bind ( field_ptr!(this , param_) ) , )
        };
    }
    pub fn operator_call_13_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
        param: LvalueRef<Const<std_discrete_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let sums: Ptr<CxxVector<f64>> =
            ({ std_discrete_distribution___param_type::__sums(LvalueRef::bind((param).clone())) })
                .const_cast();
        if (*sums.upgrade().deref()).empty() {
            return 0;
        }
        let mut p: f64 = { __canonical_76(LvalueRef::bind((g).clone())) };
        let mut i: usize = 0_usize;
        'loop_: while { ({ (*sums.upgrade().deref()).element(i) }).read() } < { p } {
            i.prefix_inc();
        }
        return i as i32;
    }
    pub fn operator_call_13_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
        param: LvalueRef<Const<std_discrete_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let sums: Ptr<CxxVector<f64>> =
            ({ std_discrete_distribution___param_type::__sums(LvalueRef::bind((param).clone())) })
                .const_cast();
        if (*sums.upgrade().deref()).empty() {
            return 0;
        }
        let mut p: f64 = { __canonical_78(LvalueRef::bind((g).clone())) };
        let mut i: usize = 0_usize;
        'loop_: while { ({ (*sums.upgrade().deref()).element(i) }).read() } < { p } {
            i.prefix_inc();
        }
        return i as i32;
    }
    pub fn operator_call_13_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_(
        this: LvalueRef<Self>,
        g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
        param: LvalueRef<Const<std_discrete_distribution___param_type>>,
    ) -> i32 {
        let this = this.as_pointer();
        let g = g.as_pointer();
        let param = param.const_cast();
        let sums: Ptr<CxxVector<f64>> =
            ({ std_discrete_distribution___param_type::__sums(LvalueRef::bind((param).clone())) })
                .const_cast();
        if (*sums.upgrade().deref()).empty() {
            return 0;
        }
        let mut p: f64 = { __canonical_80(LvalueRef::bind((g).clone())) };
        let mut i: usize = 0_usize;
        'loop_: while { ({ (*sums.upgrade().deref()).element(i) }).read() } < { p } {
            i.prefix_inc();
        }
        return i as i32;
    }
}
pub fn show_86(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_87(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_unsigned_short_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_unsigned_short_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_unsigned_short_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_88(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_long_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_long_long_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_long_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_89(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_unsigned_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_unsigned_long_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_unsigned_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_90(
    mut name: Ptr<i8>,
    d: std_uniform_real_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_real_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_real_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_91(
    mut name: Ptr<i8>,
    d: std_uniform_real_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_real_distribution_float_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_real_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_92(
    mut name: Ptr<i8>,
    d: std_exponential_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_exponential_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_exponential_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_93(
    mut name: Ptr<i8>,
    d: std_normal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_normal_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_94(
    mut name: Ptr<i8>,
    d: std_normal_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_normal_distribution_float_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_normal_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_95(
    mut name: Ptr<i8>,
    d: std_lognormal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_lognormal_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_lognormal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_96(
    mut name: Ptr<i8>,
    d: std_gamma_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_gamma_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_gamma_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_97(
    mut name: Ptr<i8>,
    d: std_chi_squared_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_chi_squared_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_chi_squared_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_98(
    mut name: Ptr<i8>,
    d: std_cauchy_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_cauchy_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_cauchy_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_99(
    mut name: Ptr<i8>,
    d: std_fisher_f_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_fisher_f_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_fisher_f_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_100(
    mut name: Ptr<i8>,
    d: std_student_t_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_student_t_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_student_t_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_101(
    mut name: Ptr<i8>,
    d: std_weibull_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_weibull_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_weibull_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_102(
    mut name: Ptr<i8>,
    d: std_extreme_value_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_extreme_value_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_extreme_value_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_103(
    mut name: Ptr<i8>,
    d: std_geometric_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_geometric_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_geometric_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_104(
    mut name: Ptr<i8>,
    d: std_poisson_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_poisson_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_105(
    mut name: Ptr<i8>,
    d: std_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_binomial_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_106(
    mut name: Ptr<i8>,
    d: std_negative_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_negative_binomial_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_negative_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_107(
    mut name: Ptr<i8>,
    d: ParameterObject<std_discrete_distribution_int_>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let d = d.as_pointer();
    let g = g.as_pointer();
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_discrete_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind((d ).clone()) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_108(
    mut name: Ptr<i8>,
    d: std_bernoulli_distribution,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_bernoulli_distribution> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_bernoulli_distribution :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as u8 as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_109(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_110(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_unsigned_short_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_unsigned_short_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_unsigned_short_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_111(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_long_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_long_long_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_long_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_112(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_unsigned_long_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_unsigned_long_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_unsigned_long_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_113(
    mut name: Ptr<i8>,
    d: std_uniform_real_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_real_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_real_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_114(
    mut name: Ptr<i8>,
    d: std_uniform_real_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_real_distribution_float_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_real_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_115(
    mut name: Ptr<i8>,
    d: std_exponential_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_exponential_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_exponential_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_116(
    mut name: Ptr<i8>,
    d: std_normal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_normal_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_normal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_117(
    mut name: Ptr<i8>,
    d: std_normal_distribution_float_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_normal_distribution_float_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_normal_distribution_float_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_118(
    mut name: Ptr<i8>,
    d: std_lognormal_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_lognormal_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_lognormal_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_119(
    mut name: Ptr<i8>,
    d: std_gamma_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_gamma_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_gamma_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_120(
    mut name: Ptr<i8>,
    d: std_chi_squared_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_chi_squared_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_chi_squared_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_121(
    mut name: Ptr<i8>,
    d: std_cauchy_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_cauchy_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_cauchy_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_122(
    mut name: Ptr<i8>,
    d: std_fisher_f_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_fisher_f_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_fisher_f_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_123(
    mut name: Ptr<i8>,
    d: std_student_t_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_student_t_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_student_t_distribution_double_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_124(
    mut name: Ptr<i8>,
    d: std_weibull_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_weibull_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_weibull_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_125(
    mut name: Ptr<i8>,
    d: std_extreme_value_distribution_double_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_extreme_value_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_extreme_value_distribution_double_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_126(
    mut name: Ptr<i8>,
    d: std_geometric_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_geometric_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_geometric_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_127(
    mut name: Ptr<i8>,
    d: std_poisson_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_poisson_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_poisson_distribution_int_ :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_128(
    mut name: Ptr<i8>,
    d: std_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_binomial_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_129(
    mut name: Ptr<i8>,
    d: std_negative_binomial_distribution_int_,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_negative_binomial_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_negative_binomial_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_130(
    mut name: Ptr<i8>,
    d: ParameterObject<std_discrete_distribution_int_>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let d = d.as_pointer();
    let g = g.as_pointer();
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_discrete_distribution_int_ :: operator_call_12_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind((d ).clone()) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_131(
    mut name: Ptr<i8>,
    d: std_bernoulli_distribution,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    let d: Value<std_bernoulli_distribution> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_bernoulli_distribution :: operator_call_10_class_std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as u8 as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_132(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_133(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_unsigned_short_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_unsigned_short_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_unsigned_short_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_134(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_long_long_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_long_long_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_long_long_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_135(
    mut name: Ptr<i8>,
    d: std_uniform_int_distribution_unsigned_long_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_int_distribution_unsigned_long_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_int_distribution_unsigned_long_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_136(
    mut name: Ptr<i8>,
    d: std_uniform_real_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_real_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_real_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_137(
    mut name: Ptr<i8>,
    d: std_uniform_real_distribution_float_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_uniform_real_distribution_float_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_uniform_real_distribution_float_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_138(
    mut name: Ptr<i8>,
    d: std_exponential_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_exponential_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_exponential_distribution_double_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_139(
    mut name: Ptr<i8>,
    d: std_normal_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_normal_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_normal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_140(
    mut name: Ptr<i8>,
    d: std_normal_distribution_float_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_normal_distribution_float_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_normal_distribution_float_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_141(
    mut name: Ptr<i8>,
    d: std_lognormal_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_lognormal_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_lognormal_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_142(
    mut name: Ptr<i8>,
    d: std_gamma_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_gamma_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_gamma_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_143(
    mut name: Ptr<i8>,
    d: std_chi_squared_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_chi_squared_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_chi_squared_distribution_double_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_144(
    mut name: Ptr<i8>,
    d: std_cauchy_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_cauchy_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_cauchy_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_145(
    mut name: Ptr<i8>,
    d: std_fisher_f_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_fisher_f_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_fisher_f_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_146(
    mut name: Ptr<i8>,
    d: std_student_t_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_student_t_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_student_t_distribution_double_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_147(
    mut name: Ptr<i8>,
    d: std_weibull_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_weibull_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_weibull_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_148(
    mut name: Ptr<i8>,
    d: std_extreme_value_distribution_double_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_extreme_value_distribution_double_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_extreme_value_distribution_double_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_149(
    mut name: Ptr<i8>,
    d: std_geometric_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_geometric_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_geometric_distribution_int_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_150(
    mut name: Ptr<i8>,
    d: std_poisson_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_poisson_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_poisson_distribution_int_ :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_151(
    mut name: Ptr<i8>,
    d: std_binomial_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_binomial_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_binomial_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_152(
    mut name: Ptr<i8>,
    d: std_negative_binomial_distribution_int_,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_negative_binomial_distribution_int_> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_negative_binomial_distribution_int_ :: operator_call_11_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_153(
    mut name: Ptr<i8>,
    d: ParameterObject<std_discrete_distribution_int_>,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let d = d.as_pointer();
    let g = g.as_pointer();
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_discrete_distribution_int_ :: operator_call_12_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind((d ).clone()) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn show_154(
    mut name: Ptr<i8>,
    d: std_bernoulli_distribution,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let g = g.as_pointer();
    let d: Value<std_bernoulli_distribution> = Rc::new(RefCell::new(d));
    printf!(b"%s", (name).clone());
    {
        let mut i: i32 = 0;
        'loop_: while i < 6 {
            'for_body: {
                printf!(
                    b" %.9g",
                    ({
                        std_bernoulli_distribution :: operator_call_10_class_std_linear_congruential_engine_unsigned_long__48271__0__2147483647_ ( LvalueRef::bind(d .as_pointer() ) , LvalueRef ::bind ( (g ).clone() ) , )
                    }) as u8 as f64
                );
            }
            i.prefix_inc();
        }
    }
    printf!(b"\n");
}
pub fn engines_155(mut name: Ptr<i8>) {
    object!(g, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_1());
    std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , ) ;
    object!(h, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(77_u64 ));
    {
        std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::discard ( LvalueRef::bind(h .as_pointer() ) , 1000_u64 , )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , )
        },
        {
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(h .as_pointer() ) , )
        },
        {
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( )
        },
        {
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( )
        }
    );
}
pub fn engines_156(mut name: Ptr<i8>) {
    object!(g, std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_1());
    std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , ) ;
    object!(h, std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_2(77_u64 ));
    {
        std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::discard ( LvalueRef::bind(h .as_pointer() ) , 1000_u64 , )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , )
        },
        {
            std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ :: operator_call ( LvalueRef::bind(h .as_pointer() ) , )
        },
        {
            std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( )
        },
        {
            std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( )
        }
    );
}
pub fn engines_157(mut name: Ptr<i8>) {
    object!(
        g,
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_1()
    );
    std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
        LvalueRef::bind(g.as_pointer()),
    );
    object!(
        h,
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::constructor_2(77_u64)
    );
    {
        std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::discard(
            LvalueRef::bind(h.as_pointer()),
            1000_u64,
        )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
                LvalueRef::bind(g.as_pointer()),
            )
        },
        {
            std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::operator_call(
                LvalueRef::bind(h.as_pointer()),
            )
        },
        { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::min() },
        { std_linear_congruential_engine_unsigned_long__16807__0__2147483647_::max() }
    );
}
pub fn engines_158(mut name: Ptr<i8>) {
    object!(
        g,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_1()
    );
    std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
        LvalueRef::bind(g.as_pointer()),
    );
    object!(
        h,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_2(77_u64)
    );
    {
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::discard(
            LvalueRef::bind(h.as_pointer()),
            1000_u64,
        )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind(g.as_pointer()),
            )
        },
        {
            std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::operator_call(
                LvalueRef::bind(h.as_pointer()),
            )
        },
        { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() },
        { std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() }
    );
}
pub fn engines_159(mut name: Ptr<i8>) {
    object!(
        g,
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_1()
    );
    std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(LvalueRef::bind(
        g.as_pointer(),
    ));
    object!(
        h,
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::constructor_2(77_u64)
    );
    {
        std_subtract_with_carry_engine_unsigned_long__24__10__24_::discard(
            LvalueRef::bind(h.as_pointer()),
            1000_u64,
        )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(
                LvalueRef::bind(g.as_pointer()),
            )
        },
        {
            std_subtract_with_carry_engine_unsigned_long__24__10__24_::operator_call(
                LvalueRef::bind(h.as_pointer()),
            )
        },
        { std_subtract_with_carry_engine_unsigned_long__24__10__24_::min() },
        { std_subtract_with_carry_engine_unsigned_long__24__10__24_::max() }
    );
}
pub fn engines_160(mut name: Ptr<i8>) {
    object!(g, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::constructor_1());
    std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , ) ;
    object!(h, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::constructor_3(77_u64 ));
    {
        std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::discard ( LvalueRef::bind(h .as_pointer() ) , 1000_u64 , )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , )
        },
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_ :: operator_call ( LvalueRef::bind(h .as_pointer() ) , )
        },
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::min ( )
        },
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__24__10__24___223__23_::max ( )
        }
    );
}
pub fn engines_161(mut name: Ptr<i8>) {
    object!(g, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::constructor_1());
    std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , ) ;
    object!(h, std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::constructor_3(77_u64 ));
    {
        std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::discard ( LvalueRef::bind(h .as_pointer() ) , 1000_u64 , )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , )
        },
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_ :: operator_call ( LvalueRef::bind(h .as_pointer() ) , )
        },
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::min ( )
        },
        {
            std_discard_block_engine_std_subtract_with_carry_engine_unsigned_long__48__5__12___389__11_::max ( )
        }
    );
}
pub fn engines_162(mut name: Ptr<i8>) {
    object!(g, std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::constructor_1());
    std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , ) ;
    object!(h, std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::constructor_3(77_u64 ));
    {
        std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::discard ( LvalueRef::bind(h .as_pointer() ) , 1000_u64 , )
    };
    printf!(
        b"%s %llu %llu %llu %llu\n",
        (name).clone(),
        {
            std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(g .as_pointer() ) , )
        },
        {
            std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_ :: operator_call ( LvalueRef::bind(h .as_pointer() ) , )
        },
        {
            std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::min ( )
        },
        {
            std_shuffle_order_engine_std_linear_congruential_engine_unsigned_long__16807__0__2147483647___256_::max ( )
        }
    );
}
pub fn all_163(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let g = g.as_pointer();
    {
        show_86(
            Ptr::<i8>::from_string_literal(b"uint"),
            {
                let __v: Value<std_uniform_int_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_int_::constructor_2(__v.as_pointer(), -5_i32, 100);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_87(
            Ptr::<i8>::from_string_literal(b"u8"),
            {
                let __v: Value<std_uniform_int_distribution_unsigned_short_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_unsigned_short_::constructor_2(
                    __v.as_pointer(),
                    0_u16,
                    65535_u16,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_88(
            Ptr::<i8>::from_string_literal(b"i64"),
            {
                let __v: Value<std_uniform_int_distribution_long_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_long_long_::constructor_2(
                    __v.as_pointer(),
                    -1000000000000_i64,
                    1000000000000_i64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_89(
            Ptr::<i8>::from_string_literal(b"full"),
            {
                let __v: Value<std_uniform_int_distribution_unsigned_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_unsigned_long_::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_90(
            Ptr::<i8>::from_string_literal(b"real"),
            {
                let __v: Value<std_uniform_real_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_real_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    -1_i32 as f64,
                    1_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_91(
            Ptr::<i8>::from_string_literal(b"realf"),
            {
                let __v: Value<std_uniform_real_distribution_float_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_real_distribution_float_::constructor_2(__v.as_pointer(), 0_f32, 3_f32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_92(
            Ptr::<i8>::from_string_literal(b"exp"),
            {
                let __v: Value<std_exponential_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_exponential_distribution_double_::constructor_2(__v.as_pointer(), 2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_93(
            Ptr::<i8>::from_string_literal(b"norm"),
            {
                let __v: Value<std_normal_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_normal_distribution_double_::constructor_2(__v.as_pointer(), 5_f64, 2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_94(
            Ptr::<i8>::from_string_literal(b"normf"),
            {
                let __v: Value<std_normal_distribution_float_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_normal_distribution_float_::constructor_2(__v.as_pointer(), 5_f32, 2_f32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_95(
            Ptr::<i8>::from_string_literal(b"logn"),
            {
                let __v: Value<std_lognormal_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_lognormal_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    0.5_f64,
                    0.25_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_96(
            Ptr::<i8>::from_string_literal(b"gamma"),
            {
                let __v: Value<std_gamma_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_gamma_distribution_double_::constructor_2(__v.as_pointer(), 2.5_f64, 1.5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_96(
            Ptr::<i8>::from_string_literal(b"gamma2"),
            {
                let __v: Value<std_gamma_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_gamma_distribution_double_::constructor_2(__v.as_pointer(), 0.5_f64, 1_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_97(
            Ptr::<i8>::from_string_literal(b"chi"),
            {
                let __v: Value<std_chi_squared_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chi_squared_distribution_double_::constructor_2(__v.as_pointer(), 3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_98(
            Ptr::<i8>::from_string_literal(b"cauchy"),
            {
                let __v: Value<std_cauchy_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_cauchy_distribution_double_::constructor_2(__v.as_pointer(), 0_f64, 1_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_99(
            Ptr::<i8>::from_string_literal(b"fisher"),
            {
                let __v: Value<std_fisher_f_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fisher_f_distribution_double_::constructor_2(__v.as_pointer(), 3_f64, 4_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_100(
            Ptr::<i8>::from_string_literal(b"student"),
            {
                let __v: Value<std_student_t_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_student_t_distribution_double_::constructor_2(__v.as_pointer(), 5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_101(
            Ptr::<i8>::from_string_literal(b"weibull"),
            {
                let __v: Value<std_weibull_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_weibull_distribution_double_::constructor_2(__v.as_pointer(), 2_f64, 3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_102(
            Ptr::<i8>::from_string_literal(b"ev"),
            {
                let __v: Value<std_extreme_value_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_extreme_value_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    1_f64,
                    2_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_103(
            Ptr::<i8>::from_string_literal(b"geo"),
            {
                let __v: Value<std_geometric_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_geometric_distribution_int_::constructor_2(__v.as_pointer(), 0.2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_104(
            Ptr::<i8>::from_string_literal(b"poisson"),
            {
                let __v: Value<std_poisson_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_poisson_distribution_int_::constructor_2(__v.as_pointer(), 4.5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_104(
            Ptr::<i8>::from_string_literal(b"poisson2"),
            {
                let __v: Value<std_poisson_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_poisson_distribution_int_::constructor_2(__v.as_pointer(), 50_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_105(
            Ptr::<i8>::from_string_literal(b"binom"),
            {
                let __v: Value<std_binomial_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_binomial_distribution_int_::constructor_2(__v.as_pointer(), 10, 0.3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_106(
            Ptr::<i8>::from_string_literal(b"negb"),
            {
                let __v: Value<std_negative_binomial_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_negative_binomial_distribution_int_::constructor_2(
                    __v.as_pointer(),
                    5,
                    0.5_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        temporary!(__tmp_28: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_27: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_26: Value<std_discrete_distribution_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_26,
                std_discrete_distribution_int_::constructor_3(
                    __tmp_26.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_27 = Rc::new(RefCell::new(CxxInitializerList::new(
                            temporary!(
                                __tmp_28 = Rc::new(RefCell::new(Box::<[_]>::from([
                                    1_f64, 5_f64, 2_f64, 0_f64, 3_f64,
                                ])))
                            )
                            .decay(),
                            5
                        )))
                    ))
                )
            );
            show_107(
                Ptr::<i8>::from_string_literal(b"disc"),
                ParameterObject::bind(__tmp_26.as_pointer()),
                LvalueRef::bind((g).clone()),
            )
        }
    };
    {
        show_108(
            Ptr::<i8>::from_string_literal(b"bern"),
            {
                let __v: Value<std_bernoulli_distribution> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_bernoulli_distribution::constructor_2(__v.as_pointer(), 0.7_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
}
pub fn all_164(
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let g = g.as_pointer();
    {
        show_109(
            Ptr::<i8>::from_string_literal(b"uint"),
            {
                let __v: Value<std_uniform_int_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_int_::constructor_2(__v.as_pointer(), -5_i32, 100);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_110(
            Ptr::<i8>::from_string_literal(b"u8"),
            {
                let __v: Value<std_uniform_int_distribution_unsigned_short_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_unsigned_short_::constructor_2(
                    __v.as_pointer(),
                    0_u16,
                    65535_u16,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_111(
            Ptr::<i8>::from_string_literal(b"i64"),
            {
                let __v: Value<std_uniform_int_distribution_long_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_long_long_::constructor_2(
                    __v.as_pointer(),
                    -1000000000000_i64,
                    1000000000000_i64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_112(
            Ptr::<i8>::from_string_literal(b"full"),
            {
                let __v: Value<std_uniform_int_distribution_unsigned_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_unsigned_long_::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_113(
            Ptr::<i8>::from_string_literal(b"real"),
            {
                let __v: Value<std_uniform_real_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_real_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    -1_i32 as f64,
                    1_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_114(
            Ptr::<i8>::from_string_literal(b"realf"),
            {
                let __v: Value<std_uniform_real_distribution_float_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_real_distribution_float_::constructor_2(__v.as_pointer(), 0_f32, 3_f32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_115(
            Ptr::<i8>::from_string_literal(b"exp"),
            {
                let __v: Value<std_exponential_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_exponential_distribution_double_::constructor_2(__v.as_pointer(), 2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_116(
            Ptr::<i8>::from_string_literal(b"norm"),
            {
                let __v: Value<std_normal_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_normal_distribution_double_::constructor_2(__v.as_pointer(), 5_f64, 2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_117(
            Ptr::<i8>::from_string_literal(b"normf"),
            {
                let __v: Value<std_normal_distribution_float_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_normal_distribution_float_::constructor_2(__v.as_pointer(), 5_f32, 2_f32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_118(
            Ptr::<i8>::from_string_literal(b"logn"),
            {
                let __v: Value<std_lognormal_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_lognormal_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    0.5_f64,
                    0.25_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_119(
            Ptr::<i8>::from_string_literal(b"gamma"),
            {
                let __v: Value<std_gamma_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_gamma_distribution_double_::constructor_2(__v.as_pointer(), 2.5_f64, 1.5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_119(
            Ptr::<i8>::from_string_literal(b"gamma2"),
            {
                let __v: Value<std_gamma_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_gamma_distribution_double_::constructor_2(__v.as_pointer(), 0.5_f64, 1_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_120(
            Ptr::<i8>::from_string_literal(b"chi"),
            {
                let __v: Value<std_chi_squared_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chi_squared_distribution_double_::constructor_2(__v.as_pointer(), 3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_121(
            Ptr::<i8>::from_string_literal(b"cauchy"),
            {
                let __v: Value<std_cauchy_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_cauchy_distribution_double_::constructor_2(__v.as_pointer(), 0_f64, 1_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_122(
            Ptr::<i8>::from_string_literal(b"fisher"),
            {
                let __v: Value<std_fisher_f_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fisher_f_distribution_double_::constructor_2(__v.as_pointer(), 3_f64, 4_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_123(
            Ptr::<i8>::from_string_literal(b"student"),
            {
                let __v: Value<std_student_t_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_student_t_distribution_double_::constructor_2(__v.as_pointer(), 5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_124(
            Ptr::<i8>::from_string_literal(b"weibull"),
            {
                let __v: Value<std_weibull_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_weibull_distribution_double_::constructor_2(__v.as_pointer(), 2_f64, 3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_125(
            Ptr::<i8>::from_string_literal(b"ev"),
            {
                let __v: Value<std_extreme_value_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_extreme_value_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    1_f64,
                    2_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_126(
            Ptr::<i8>::from_string_literal(b"geo"),
            {
                let __v: Value<std_geometric_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_geometric_distribution_int_::constructor_2(__v.as_pointer(), 0.2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_127(
            Ptr::<i8>::from_string_literal(b"poisson"),
            {
                let __v: Value<std_poisson_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_poisson_distribution_int_::constructor_2(__v.as_pointer(), 4.5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_127(
            Ptr::<i8>::from_string_literal(b"poisson2"),
            {
                let __v: Value<std_poisson_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_poisson_distribution_int_::constructor_2(__v.as_pointer(), 50_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_128(
            Ptr::<i8>::from_string_literal(b"binom"),
            {
                let __v: Value<std_binomial_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_binomial_distribution_int_::constructor_2(__v.as_pointer(), 10, 0.3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_129(
            Ptr::<i8>::from_string_literal(b"negb"),
            {
                let __v: Value<std_negative_binomial_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_negative_binomial_distribution_int_::constructor_2(
                    __v.as_pointer(),
                    5,
                    0.5_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        temporary!(__tmp_31: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_30: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_29: Value<std_discrete_distribution_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_29,
                std_discrete_distribution_int_::constructor_3(
                    __tmp_29.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_30 = Rc::new(RefCell::new(CxxInitializerList::new(
                            temporary!(
                                __tmp_31 = Rc::new(RefCell::new(Box::<[_]>::from([
                                    1_f64, 5_f64, 2_f64, 0_f64, 3_f64,
                                ])))
                            )
                            .decay(),
                            5
                        )))
                    ))
                )
            );
            show_130(
                Ptr::<i8>::from_string_literal(b"disc"),
                ParameterObject::bind(__tmp_29.as_pointer()),
                LvalueRef::bind((g).clone()),
            )
        }
    };
    {
        show_131(
            Ptr::<i8>::from_string_literal(b"bern"),
            {
                let __v: Value<std_bernoulli_distribution> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_bernoulli_distribution::constructor_2(__v.as_pointer(), 0.7_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
}
pub fn all_165(g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>) {
    let g = g.as_pointer();
    {
        show_132(
            Ptr::<i8>::from_string_literal(b"uint"),
            {
                let __v: Value<std_uniform_int_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_int_::constructor_2(__v.as_pointer(), -5_i32, 100);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_133(
            Ptr::<i8>::from_string_literal(b"u8"),
            {
                let __v: Value<std_uniform_int_distribution_unsigned_short_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_unsigned_short_::constructor_2(
                    __v.as_pointer(),
                    0_u16,
                    65535_u16,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_134(
            Ptr::<i8>::from_string_literal(b"i64"),
            {
                let __v: Value<std_uniform_int_distribution_long_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_long_long_::constructor_2(
                    __v.as_pointer(),
                    -1000000000000_i64,
                    1000000000000_i64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_135(
            Ptr::<i8>::from_string_literal(b"full"),
            {
                let __v: Value<std_uniform_int_distribution_unsigned_long_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_int_distribution_unsigned_long_::constructor_1(__v.as_pointer());
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_136(
            Ptr::<i8>::from_string_literal(b"real"),
            {
                let __v: Value<std_uniform_real_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_real_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    -1_i32 as f64,
                    1_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_137(
            Ptr::<i8>::from_string_literal(b"realf"),
            {
                let __v: Value<std_uniform_real_distribution_float_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_uniform_real_distribution_float_::constructor_2(__v.as_pointer(), 0_f32, 3_f32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_138(
            Ptr::<i8>::from_string_literal(b"exp"),
            {
                let __v: Value<std_exponential_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_exponential_distribution_double_::constructor_2(__v.as_pointer(), 2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_139(
            Ptr::<i8>::from_string_literal(b"norm"),
            {
                let __v: Value<std_normal_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_normal_distribution_double_::constructor_2(__v.as_pointer(), 5_f64, 2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_140(
            Ptr::<i8>::from_string_literal(b"normf"),
            {
                let __v: Value<std_normal_distribution_float_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_normal_distribution_float_::constructor_2(__v.as_pointer(), 5_f32, 2_f32);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_141(
            Ptr::<i8>::from_string_literal(b"logn"),
            {
                let __v: Value<std_lognormal_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_lognormal_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    0.5_f64,
                    0.25_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_142(
            Ptr::<i8>::from_string_literal(b"gamma"),
            {
                let __v: Value<std_gamma_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_gamma_distribution_double_::constructor_2(__v.as_pointer(), 2.5_f64, 1.5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_142(
            Ptr::<i8>::from_string_literal(b"gamma2"),
            {
                let __v: Value<std_gamma_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_gamma_distribution_double_::constructor_2(__v.as_pointer(), 0.5_f64, 1_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_143(
            Ptr::<i8>::from_string_literal(b"chi"),
            {
                let __v: Value<std_chi_squared_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_chi_squared_distribution_double_::constructor_2(__v.as_pointer(), 3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_144(
            Ptr::<i8>::from_string_literal(b"cauchy"),
            {
                let __v: Value<std_cauchy_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_cauchy_distribution_double_::constructor_2(__v.as_pointer(), 0_f64, 1_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_145(
            Ptr::<i8>::from_string_literal(b"fisher"),
            {
                let __v: Value<std_fisher_f_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_fisher_f_distribution_double_::constructor_2(__v.as_pointer(), 3_f64, 4_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_146(
            Ptr::<i8>::from_string_literal(b"student"),
            {
                let __v: Value<std_student_t_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_student_t_distribution_double_::constructor_2(__v.as_pointer(), 5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_147(
            Ptr::<i8>::from_string_literal(b"weibull"),
            {
                let __v: Value<std_weibull_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_weibull_distribution_double_::constructor_2(__v.as_pointer(), 2_f64, 3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_148(
            Ptr::<i8>::from_string_literal(b"ev"),
            {
                let __v: Value<std_extreme_value_distribution_double_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_extreme_value_distribution_double_::constructor_2(
                    __v.as_pointer(),
                    1_f64,
                    2_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_149(
            Ptr::<i8>::from_string_literal(b"geo"),
            {
                let __v: Value<std_geometric_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_geometric_distribution_int_::constructor_2(__v.as_pointer(), 0.2_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_150(
            Ptr::<i8>::from_string_literal(b"poisson"),
            {
                let __v: Value<std_poisson_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_poisson_distribution_int_::constructor_2(__v.as_pointer(), 4.5_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_150(
            Ptr::<i8>::from_string_literal(b"poisson2"),
            {
                let __v: Value<std_poisson_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_poisson_distribution_int_::constructor_2(__v.as_pointer(), 50_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_151(
            Ptr::<i8>::from_string_literal(b"binom"),
            {
                let __v: Value<std_binomial_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_binomial_distribution_int_::constructor_2(__v.as_pointer(), 10, 0.3_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        show_152(
            Ptr::<i8>::from_string_literal(b"negb"),
            {
                let __v: Value<std_negative_binomial_distribution_int_> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_negative_binomial_distribution_int_::constructor_2(
                    __v.as_pointer(),
                    5,
                    0.5_f64,
                );
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
    {
        temporary!(__tmp_34: Value<Box<[ f64 ]> > = Rc::new(RefCell::new((0..5).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_33: Value<CxxInitializerList<f64> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_32: Value<std_discrete_distribution_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(
                __tmp_32,
                std_discrete_distribution_int_::constructor_3(
                    __tmp_32.as_pointer(),
                    ParameterObject::bind(temporary!(
                        __tmp_33 = Rc::new(RefCell::new(CxxInitializerList::new(
                            temporary!(
                                __tmp_34 = Rc::new(RefCell::new(Box::<[_]>::from([
                                    1_f64, 5_f64, 2_f64, 0_f64, 3_f64,
                                ])))
                            )
                            .decay(),
                            5
                        )))
                    ))
                )
            );
            show_153(
                Ptr::<i8>::from_string_literal(b"disc"),
                ParameterObject::bind(__tmp_32.as_pointer()),
                LvalueRef::bind((g).clone()),
            )
        }
    };
    {
        show_154(
            Ptr::<i8>::from_string_literal(b"bern"),
            {
                let __v: Value<std_bernoulli_distribution> =
                    Rc::new(RefCell::new(ZeroInitialization::zero_init()));
                std_bernoulli_distribution::constructor_2(__v.as_pointer(), 0.7_f64);
                Rc::try_unwrap(__v).ok().unwrap().into_inner()
            },
            LvalueRef::bind((g).clone()),
        )
    };
}
pub fn main() {
    __cpp2rust_init_globals();
    libcc2rs::cpp2rust_exit(main_0());
}
fn main_0() -> i32 {
    {
        engines_155(Ptr::<i8>::from_string_literal(b"mt"))
    };
    {
        engines_156(Ptr::<i8>::from_string_literal(b"mt64"))
    };
    {
        engines_157(Ptr::<i8>::from_string_literal(b"min0"))
    };
    {
        engines_158(Ptr::<i8>::from_string_literal(b"min"))
    };
    {
        engines_159(Ptr::<i8>::from_string_literal(b"r24b"))
    };
    {
        engines_160(Ptr::<i8>::from_string_literal(b"r24"))
    };
    {
        engines_161(Ptr::<i8>::from_string_literal(b"r48"))
    };
    {
        engines_162(Ptr::<i8>::from_string_literal(b"knuth"))
    };
    object!(a, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(1_u64 ));
    {
        all_163(LvalueRef::bind(a.as_pointer()))
    };
    object!(b, std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::constructor_2(2_u64 ));
    {
        all_164(LvalueRef::bind(b.as_pointer()))
    };
    object!(
        c,
        std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::constructor_2(3_u64)
    );
    {
        all_165(LvalueRef::bind(c.as_pointer()))
    };
    object!(seq, std_seed_seq, |seq| {
        temporary!(__tmp_36: Value<Box<[ i32 ]> > = Rc::new(RefCell::new((0..3).map(|_| ZeroInitialization::zero_init()).collect())));
        temporary!(__tmp_35: Value<CxxInitializerList<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        std_seed_seq::constructor_2_1(
            seq.clone(),
            ParameterObject::bind(temporary!(
                __tmp_35 = Rc::new(RefCell::new(CxxInitializerList::new(
                    temporary!(__tmp_36 = Rc::new(RefCell::new(Box::<[_]>::from([1, 2, 3,]))))
                        .decay(),
                    3
                )))
            )),
        )
    });
    object!(s, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_3_1(LvalueRef::bind(seq .as_pointer() )));
    printf!(
        b"%u\n",
        ({
            std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(s .as_pointer() ) , )
        }) as u32
    );
    object!(mut v, CxxVector<i32>, |v| CxxVector::construct(
        v,
        (101_usize,)
    ));
    {
        temporary!(__tmp_37: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_38: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_37 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_38 = Rc::new(RefCell::new((v).end())));
            iota_166(
                ParameterObject::bind(__tmp_37.as_pointer()),
                ParameterObject::bind(__tmp_38.as_pointer()),
                0,
            )
        }
    };
    {
        temporary!(__tmp_39: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_40: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_39 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_40 = Rc::new(RefCell::new((v).end())));
            shuffle_167(
                ParameterObject::bind(__tmp_39.as_pointer()),
                ParameterObject::bind(__tmp_40.as_pointer()),
                LvalueRef::bind(a.as_pointer()),
            )
        }
    };
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            printf!(b"%d ", x);
        }
    }
    printf!(b"\n");
    {
        temporary!(__tmp_41: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_43: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_42: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_41 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_42, {
                let __n: Value<isize> = Rc::new(RefCell::new(10_isize));
                Addition::addition(
                    __tmp_42.as_pointer(),
                    (temporary!(__tmp_43 = Rc::new(RefCell::new((v).begin())))).bind_lvalue_const(),
                    __n.as_pointer().bind_lvalue_const(),
                )
            });
            shuffle_168(
                ParameterObject::bind(__tmp_41.as_pointer()),
                ParameterObject::bind(__tmp_42.as_pointer()),
                LvalueRef::bind(c.as_pointer()),
            )
        }
    };
    {
        temporary!(__tmp_44: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        temporary!(__tmp_45: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        {
            temporary!(__tmp_44 = Rc::new(RefCell::new((v).begin())));
            temporary!(__tmp_45 = Rc::new(RefCell::new((v).end())));
            shuffle_169(
                ParameterObject::bind(__tmp_44.as_pointer()),
                ParameterObject::bind(__tmp_45.as_pointer()),
                LvalueRef::bind(b.as_pointer()),
            )
        }
    };
    let mut h: i64 = 0_i64;
    {
        let __begin1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).begin()));
        let __end1: Value<RandomAccessIterator<i32>> = Rc::new(RefCell::new((v).end()));
        'loop_: for _ in Iterator::new(
            (__begin1.as_pointer()).bind_lvalue(),
            (__end1.as_pointer()).bind_lvalue_const(),
        ) {
            let mut x: i32 =
                (Indirection::indirection((__begin1.as_pointer()).bind_lvalue_const()))
                    .as_pointer()
                    .read();
            h = ((h * 31_i64) % 1000003_i64) + (x as i64);
        }
    }
    printf!(b"%ld\n", h);
    let dice : Value<std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ > = Rc::new(RefCell::new({ temporary!(__tmp_46: Value<std_uniform_int_distribution_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));temporary!(__tmp_47: Value<Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));  { temporary!(__tmp_46, std_uniform_int_distribution_int_::constructor_2(__tmp_46.as_pointer(), 1 , 6 ) ); temporary!(__tmp_47 = Rc::new(RefCell::new(  { ref_170 ( LvalueRef ::bind ( a .as_pointer() ) , ) }   ))); bind_15 ( RvalueRef ::bind ( __tmp_46.as_pointer() ) , RvalueRef ::bind ( __tmp_47.as_pointer() ) , ) }   } )) ;
    printf!(
        b"%d %d\n",
        {
            std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ :: operator_call_2 ( LvalueRef::bind(dice .as_pointer() ) , )
        },
        {
            std___cpp2rust_bind_std___cpp2rust_deduced__std_uniform_int_distribution_int___std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ :: operator_call_2 ( LvalueRef::bind(dice .as_pointer() ) , )
        }
    );
    let rd: Value<std_random_device> = Rc::new(RefCell::new(<std_random_device>::default()));
    object!(r, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(  ( { std_random_device :: operator_call ( LvalueRef::bind(rd .as_pointer() ) , ) } ) as u64   ));
    {
        temporary!(__tmp_48: Value<std_uniform_int_distribution_int_ > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
        printf!(
            b"%d\n",
            (({
                std_uniform_int_distribution_int_ :: operator_call_11_class_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ ( LvalueRef::bind(temporary!(__tmp_48, std_uniform_int_distribution_int_::constructor_2(__tmp_48.as_pointer(), 0 , 9 ) )) , LvalueRef ::bind ( r .as_pointer() ) , )
            }) < 10) as i32
        )
    };
    object!(c1, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(5_u64 ));
    object!(c2, std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::constructor_2(5_u64 ));
    printf!(
        b"%d",
        ({
            operator_eq_42(
                LvalueRef::bind(c1.as_pointer()),
                LvalueRef::bind(c2.as_pointer()),
            )
        }) as i32
    );
    std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ :: operator_call ( LvalueRef::bind(c1 .as_pointer() ) , ) ;
    printf!(
        b"%d\n",
        ({
            operator_eq_42(
                LvalueRef::bind(c1.as_pointer()),
                LvalueRef::bind(c2.as_pointer()),
            )
        }) as i32
    );
    0
}
pub fn iter_swap_171(
    a: ParameterObject<RandomAccessIterator<i32>>,
    b: ParameterObject<RandomAccessIterator<i32>>,
) {
    let a = a.as_pointer();
    let b = b.as_pointer();
    swap(
        ((Indirection::indirection(((a).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
        ((Indirection::indirection(((b).clone()).bind_lvalue_const())).as_pointer()).bind_lvalue(),
    );
}
pub fn iota_166(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    mut value: i32,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    'loop_: while NotEqualComparable::is_not_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        'for_body: {
            (Indirection::indirection(((first).clone()).bind_lvalue_const()))
                .as_pointer()
                .write(value);
            value.prefix_inc();
        }
        PrefixIncrement::prefix_increment(((first).clone()).bind_lvalue()).as_pointer();
    }
}
pub fn shuffle_167(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let g = g.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return;
    }
    let mut size: u64 = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    }) as u64;
    let mut generated : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::max ( ) } ) as u64 ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_::min ( ) } ) as u64 ) as u64   ) ;
    let mut i: u64 = 1_u64;
    if (generated).wrapping_div(size) >= size {
        if (size).wrapping_rem(2_u64) == 0_u64 {
            let mut j: u64 = { __random_up_to_6(LvalueRef::bind((g).clone()), 1_u64) };
            {
                temporary!(__tmp_49: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_50: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_49, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_49.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_50, {
                        let __n: Value<isize> = Rc::new(RefCell::new(j as isize));
                        Addition::addition(
                            __tmp_50.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_49.as_pointer()),
                        ParameterObject::bind(__tmp_50.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while i < size {
            let mut x: u64 = {
                __random_up_to_6(
                    LvalueRef::bind((g).clone()),
                    (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                        .wrapping_sub(1_u64),
                )
            };
            {
                temporary!(__tmp_51: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_52: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_51, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_51.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_52, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_div((i).wrapping_add(2_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_52.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_51.as_pointer()),
                        ParameterObject::bind(__tmp_52.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_53: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_54: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_53, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_53.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_54, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_rem((i).wrapping_add(1_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_54.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_53.as_pointer()),
                        ParameterObject::bind(__tmp_54.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while i < size {
        'for_body: {
            {
                temporary!(__tmp_55: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_56: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_55, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_55.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_56, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ({ __random_up_to_6(LvalueRef::bind((g).clone()), i) }) as isize,
                        ));
                        Addition::addition(
                            __tmp_56.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_55.as_pointer()),
                        ParameterObject::bind(__tmp_56.as_pointer()),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub fn shuffle_168(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_linear_congruential_engine_unsigned_long__48271__0__2147483647_>,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let g = g.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return;
    }
    let mut size: u64 = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    }) as u64;
    let mut generated: u64 =
        ((({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::max() }) as u64)
            as u64)
            .wrapping_sub(
                (({ std_linear_congruential_engine_unsigned_long__48271__0__2147483647_::min() })
                    as u64) as u64,
            );
    let mut i: u64 = 1_u64;
    if (generated).wrapping_div(size) >= size {
        if (size).wrapping_rem(2_u64) == 0_u64 {
            let mut j: u64 = { __random_up_to_10(LvalueRef::bind((g).clone()), 1_u64) };
            {
                temporary!(__tmp_57: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_58: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_57, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_57.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_58, {
                        let __n: Value<isize> = Rc::new(RefCell::new(j as isize));
                        Addition::addition(
                            __tmp_58.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_57.as_pointer()),
                        ParameterObject::bind(__tmp_58.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while i < size {
            let mut x: u64 = {
                __random_up_to_10(
                    LvalueRef::bind((g).clone()),
                    (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                        .wrapping_sub(1_u64),
                )
            };
            {
                temporary!(__tmp_59: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_60: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_59, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_59.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_60, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_div((i).wrapping_add(2_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_60.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_59.as_pointer()),
                        ParameterObject::bind(__tmp_60.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_61: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_62: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_61, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_61.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_62, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_rem((i).wrapping_add(1_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_62.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_61.as_pointer()),
                        ParameterObject::bind(__tmp_62.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while i < size {
        'for_body: {
            {
                temporary!(__tmp_63: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_64: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_63, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_63.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_64, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ({ __random_up_to_10(LvalueRef::bind((g).clone()), i) }) as isize,
                        ));
                        Addition::addition(
                            __tmp_64.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_63.as_pointer()),
                        ParameterObject::bind(__tmp_64.as_pointer()),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}
pub fn shuffle_169(
    first: ParameterObject<RandomAccessIterator<i32>>,
    last: ParameterObject<RandomAccessIterator<i32>>,
    g: LvalueRef<std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_ >,
) {
    let first = first.as_pointer();
    let last = last.as_pointer();
    let g = g.as_pointer();
    if Cpp17EqualityComparable::is_equal(
        ((first).clone()).bind_lvalue_const(),
        ((last).clone()).bind_lvalue_const(),
    ) {
        return;
    }
    let mut size: u64 = ({
        let __r: Value<isize> = Rc::new(RefCell::new(0));
        Subtraction::subtraction(
            __r.as_pointer(),
            ((last).clone()).bind_lvalue_const(),
            ((first).clone()).bind_lvalue_const(),
        );
        __r.as_pointer().read()
    }) as u64;
    let mut generated : u64 = (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::max ( ) } ) as u64 ) as u64   ) . wrapping_sub (   ( ( { std_mersenne_twister_engine_unsigned_long__64__312__156__31__13043109905998158313__29__6148914691236517205__17__8202884508482404352__37__18444473444759240704__43__6364136223846793005_::min ( ) } ) as u64 ) as u64   ) ;
    let mut i: u64 = 1_u64;
    if (generated).wrapping_div(size) >= size {
        if (size).wrapping_rem(2_u64) == 0_u64 {
            let mut j: u64 = { __random_up_to_8(LvalueRef::bind((g).clone()), 1_u64) };
            {
                temporary!(__tmp_65: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_66: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_65, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_65.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_66, {
                        let __n: Value<isize> = Rc::new(RefCell::new(j as isize));
                        Addition::addition(
                            __tmp_66.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_65.as_pointer()),
                        ParameterObject::bind(__tmp_66.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        'loop_: while i < size {
            let mut x: u64 = {
                __random_up_to_8(
                    LvalueRef::bind((g).clone()),
                    (((i).wrapping_add(1_u64)).wrapping_mul((i).wrapping_add(2_u64)))
                        .wrapping_sub(1_u64),
                )
            };
            {
                temporary!(__tmp_67: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_68: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_67, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_67.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_68, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_div((i).wrapping_add(2_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_68.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_67.as_pointer()),
                        ParameterObject::bind(__tmp_68.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
            {
                temporary!(__tmp_69: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_70: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_69, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_69.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_70, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ((x).wrapping_rem((i).wrapping_add(1_u64))) as isize,
                        ));
                        Addition::addition(
                            __tmp_70.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_69.as_pointer()),
                        ParameterObject::bind(__tmp_70.as_pointer()),
                    )
                }
            };
            i.prefix_inc();
        }
        return;
    }
    'loop_: while i < size {
        'for_body: {
            {
                temporary!(__tmp_71: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                temporary!(__tmp_72: Value<RandomAccessIterator<i32> > = Rc::new(RefCell::new(ZeroInitialization::zero_init())));
                {
                    temporary!(__tmp_71, {
                        let __n: Value<isize> = Rc::new(RefCell::new(i as isize));
                        Addition::addition(
                            __tmp_71.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    temporary!(__tmp_72, {
                        let __n: Value<isize> = Rc::new(RefCell::new(
                            ({ __random_up_to_8(LvalueRef::bind((g).clone()), i) }) as isize,
                        ));
                        Addition::addition(
                            __tmp_72.as_pointer(),
                            ((first).clone()).bind_lvalue_const(),
                            __n.as_pointer().bind_lvalue_const(),
                        )
                    });
                    iter_swap_171(
                        ParameterObject::bind(__tmp_71.as_pointer()),
                        ParameterObject::bind(__tmp_72.as_pointer()),
                    )
                }
            };
        }
        i.prefix_inc();
    }
}pub fn ref_170 ( object: LvalueRef<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_ >, ) -> Ptr<std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253_>{
    let object = object.as_pointer();
    return ((object).clone()).bind_lvalue().as_pointer();
}
pub fn allocator_allocate_172(
    self_: LvalueRef<CxxAllocator<u32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<u32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<u32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_173(
    self_: LvalueRef<CxxAllocator<f64>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<f64> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<f64> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_allocate_174(
    self_: LvalueRef<CxxAllocator<i32>>,
    mut n: usize,
    mut _a2: AnyPtr,
) -> Ptr<i32> {
    let self_ = self_.as_pointer();
    return <CxxAllocator<i32> as Cpp17Allocator>::allocate(((self_).clone()).bind_lvalue(), n);
}
pub fn allocator_max_size_175(_a0: LvalueRef<Const<CxxAllocator<u32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<u32>() as u64) as usize;
}
pub fn allocator_max_size_176(_a0: LvalueRef<Const<CxxAllocator<f64>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<f64>() as u64) as usize;
}
pub fn allocator_max_size_177(_a0: LvalueRef<Const<CxxAllocator<i32>>>) -> usize {
    let _a0 = _a0.const_cast();
    return (((-1_i32 as usize) as usize).wrapping_div(2_usize) as u64)
        .wrapping_div(::std::mem::size_of::<i32>() as u64) as usize;
}
pub fn allocator_construct_178(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: RvalueRef<u32>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_179(
    _a0: LvalueRef<CxxAllocator<u32>>,
    mut object: Ptr<u32>,
    args: LvalueRef<Const<u32>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_180(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<u32>();
        (__p.clone()).write(0_u32);
        __p
    };
}
pub fn allocator_construct_181(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: LvalueRef<Const<f64>>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.const_cast();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_182(
    _a0: LvalueRef<CxxAllocator<f64>>,
    mut object: Ptr<f64>,
    args: RvalueRef<f64>,
) {
    let _a0 = _a0.as_pointer();
    let args = args.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<f64>();
        (__p.clone()).write(args.read());
        __p
    };
}
pub fn allocator_construct_183(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
    {
        let __p = ((object).to_any()).reinterpret_cast::<i32>();
        (__p.clone()).write(0_i32);
        __p
    };
}
pub fn allocator_destroy_184(_a0: LvalueRef<CxxAllocator<u32>>, mut object: Ptr<u32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_185(_a0: LvalueRef<CxxAllocator<f64>>, mut object: Ptr<f64>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_destroy_186(_a0: LvalueRef<CxxAllocator<i32>>, mut object: Ptr<i32>) {
    let _a0 = _a0.as_pointer();
}
pub fn allocator_operator_EqualEqual_187(
    _a0: LvalueRef<Const<CxxAllocator<f64>>>,
    _a1: LvalueRef<Const<CxxAllocator<f64>>>,
) -> bool {
    let _a0 = _a0.const_cast();
    let _a1 = _a1.const_cast();
    return true;
}
impl CopyAssignable for std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { fn copy_assign(this: LvalueRef<Self>, _: LvalueRef<Const<Self>>) -> LvalueRef<Self> { unreachable!("std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::copy_assign is never defined") } }
impl MoveAssignable for std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___ { fn move_assign(this: LvalueRef<Self>, _: RvalueRef<Self>) -> LvalueRef<Self> { unreachable!("std_tuple_std_reference_wrapper_std_mersenne_twister_engine_unsigned_long__32__624__397__31__2567483615__11__4294967295__7__2636928640__15__4022730752__18__1812433253___::move_assign is never defined") } }
pub fn __cpp2rust_init_globals() {
    let _ = default_seed_19.with(|_| ());
    let _ = default_seed_23.with(|_| ());
    let _ = default_seed_41.with(|_| ());
    let _ = default_seed_56.with(|_| ());
    let _ = default_seed_60.with(|_| ());
    let _ = default_seed_64.with(|_| ());
}
