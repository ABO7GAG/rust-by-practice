
#![allow(unused_variables, unused_mut)]

use std::mem::size_of_val;

fn main() {
    println!("Starting again from the start...\n");

    let x: i32 = 4;
    let u: i32 = 4;

    if x == u {
        println!("You are f*cking right");
    } else {
        println!("I don't think so");
    }

    println!("\n--- Rust by Practice ---\n");

    exercise_01();
    exercise_02();
    exercise_03();
    exercise_04();
    exercise_05();
    exercise_06();
    exercise_07();
    exercise_08();
    exercise_09();
    exercise_10();
    exercise_11();
    exercise_12();
    exercise_13();
    exercise_14();
    exercise_15();
    exercise_16();
    exercise_17();
    exercise_18();
    exercise_19();
    exercise_20();
    exercise_21();
    exercise_22();
    exercise_23();
    exercise_24();
    exercise_25();
    exercise_26();
    exercise_27();
    exercise_28();
    exercise_29();
    exercise_30();
    exercise_31();
    exercise_32();
    exercise_33();
    exercise_34();
    exercise_35();
    exercise_36();
    exercise_37();
    exercise_38();
    exercise_39();
    exercise_40();
    exercise_41();
    exercise_42();
    exercise_43();
    exercise_44();
    exercise_45();
    exercise_46();
    exercise_47();
    exercise_48();
    exercise_49();
    exercise_50();
}

// Exercise 01: Variable Initialization
fn exercise_01() {
    let x: i32 = 5;
    let _y: i32;

    assert_eq!(x, 5);

    println!("Exercise 01: Success!");
}

// Exercise 02: Mutable Variables
fn exercise_02() {
    let mut x: i32 = 1;
    x += 2;

    assert_eq!(x, 3);

    println!("Exercise 02: Success!");
}

// Exercise 03: Variable Scope and Shadowing
fn exercise_03() {
    let x: i32 = 10;
    let y: i32 = 15;

    {
        let x: i32 = 100;
        let y: i32 = 5;

        println!("Inner scope: x = {}, y = {}", x, y);
    }

    println!("Outer scope: x = {}, y = {}", x, y);

    println!("Exercise 03: Success!");
}

// Exercise 04: Functions and Return Values
fn exercise_04() {
    let x = define_x();

    println!("{}, world", x);
    println!("Exercise 04: Success!");
}

fn define_x() -> String {
    let x = String::from("hello");
    x
}

// Exercise 05: Shadowing and Scope
fn exercise_05() {
    let x: i32 = 12;

    {
        let x: i32 = 5;
        assert_eq!(x, 5);
    }

    assert_eq!(x, 12);

    let x = 42;

    println!("Exercise 05: {}", x);
    println!("Exercise 05: Success!");
}

// Exercise 06: Mutability and Shadowing
fn exercise_06() {
    let mut x: i32 = 1;

    x = 7;
    x += 3;

    let y = 4;
    let y = String::from("I can also be bound to text!");

    println!("Exercise 06: Success!");
}

// Exercise 07: Unused Variables
fn exercise_07() {
    let _x = 1;

    println!("Exercise 07: Success!");
}

// Exercise 08: Mutable Tuple Destructuring
fn exercise_08() {
    let (mut x, y) = (1, 2);

    x += 2;

    assert_eq!(x, 3);
    assert_eq!(y, 2);

    println!("Exercise 08: Success!");
}

// Exercise 09: Destructuring Assignment
fn exercise_09() {
    let (x, y);

    (x, ..) = (3, 4);
    [.., y] = [1, 2];

    assert_eq!([x, y], [3, 2]);

    println!("Exercise 09: Success!");
}

// Exercise 10: Integers
fn exercise_10() {
    let x: i32 = 5;
    let y = 5;
    let z = 10;

    println!("Type of z is inferred as i32: {}", z);
    println!("Exercise 10: Success!");
}

// Exercise 11: Integer Type Casting
fn exercise_11() {
    let v: u16 = 38_u8 as u16;

    println!("Exercise 11: Success!");
}

// Exercise 12: Generics and Type Introspection
fn exercise_12() {
    let x = 5;

    assert_eq!("i32".to_string(), type_of(&x));

    println!("Exercise 12: Success!");
}

fn type_of<T>(_: &T) -> String {
    format!("{}", std::any::type_name::<T>())
}

// Exercise 13: Integer Limits
fn exercise_13() {
    assert_eq!(i8::MAX, 127);
    assert_eq!(u8::MAX, 255);

    println!("Exercise 13: Success!");
}

// Exercise 14: Checked Arithmetic
fn exercise_14() {
    let v1 = 251_u8 + 4;
    let v2 = i8::checked_add(119, 8).unwrap();

    println!("{}, {}", v1, v2);
    println!("Exercise 14: Success!");
}

// Exercise 15: Integer Literals and Assert
fn exercise_15() {
    let v = 1_024 + 0xff + 0o77 + 0b1111_1111;

    assert!(v == 1597);

    println!("Exercise 15: Success!");
}

// Exercise 16: Floating-Point Types
fn exercise_16() {
    let x = 1_000.000_1;
    let y: f32 = 0.12;
    let z = 0.01_f64;

    assert_eq!(type_of(&x), "f64".to_string());

    println!("Exercise 16: Success!");
}

// Exercise 17: Floating-Point Precision
fn exercise_17() {
    assert_eq!(
        0.1_f64 + 0.2_f64 - 0.00000000000000004_f64,
        0.3_f64
    );

    println!("Exercise 17: Success!");
}

// Exercise 18: Loops and Ranges
fn exercise_18() {
    let mut sum = 0;

    for i in -3..2 {
        sum += i;
    }

    assert_eq!(sum, -5);

    for c in 97..=122 {
        println!("{}", c);
    }

    println!("Exercise 18: Success!");
}

// Exercise 19: Range and RangeInclusive
fn exercise_19() {
    use std::ops::{Range, RangeInclusive};

    assert_eq!(
        1..5,
        Range { start: 1, end: 5 }
    );

    assert_eq!(
        1..=5,
        RangeInclusive::new(1, 5)
    );

    println!("Exercise 19: Success!");
}

// Exercise 20: Arithmetic and Bitwise Operations
fn exercise_20() {
    assert!(1u32 + 2 == 3);
    assert!(1i32 - 2 == -1);
    assert!(1i8 - 2 == -1);
    assert!(3 * 50 == 150);

    assert_eq!(
        9.600000000000001_f64 / 3.2_f64,
        3.0000000000000004_f64
    );

    assert!(24 % 5 == 4);

    assert!(true && false == false);
    assert!(true || false == true);
    assert!(!true == false);

    println!("0011 AND 0101 is {:04b}", 0b0011u32 & 0b0101);
    println!("0011 OR 0101 is {:04b}", 0b0011u32 | 0b0101);
    println!("0011 XOR 0101 is {:04b}", 0b0011u32 ^ 0b0101);

    println!("1 << 5 is {}", 1u32 << 5);
    println!("0x80 >> 2 is 0x{:x}", 0x80u32 >> 2);

    println!("Exercise 20: Success!");
}

// Exercise 21: Character Size and Unicode
fn exercise_21() {
    let c1 = 'a';
    assert_eq!(size_of_val(&c1), 4);

    let c2 = '中';
    assert_eq!(size_of_val(&c2), 4);

    println!("Exercise 21: Success!");
}

// Exercise 22: String Slices and Function Parameters
fn exercise_22() {
    let c1 = "中";
    print_char(c1);

    println!("Exercise 22: Success!");
}

fn print_char(c: &str) {
    println!("{}", c);
}

// Exercise 23: Boolean Negation
fn exercise_23() {
    let _f: bool = false;
    let t = false;

    if !t {
        println!("Exercise 23: Success!");
    }
}

// Exercise 24: Boolean Equality
fn exercise_24() {
    let f = true;
    let t = true;

    assert_eq!(t, f);

    println!("Exercise 24: Success!");
}

// Exercise 25: Unit Type and Implicit Return
fn exercise_25() {
    let _v: () = ();

    let v = ();
    assert_eq!(v, implicitly_ret_unit());

    println!("Exercise 25: Success!");
}

fn implicitly_ret_unit() {
    println!("I will return a ()");
}

fn explicitly_ret_unit() -> () {
    println!("I will return a ()");
}

// Exercise 26: Size of Unit Type
fn exercise_26() {
    let unit: () = ();

    assert!(size_of_val(&unit) == 0);

    println!("Exercise 26: Success!");
}

// Exercise 27: Block Expressions and Unit Type
fn exercise_27() {
    let v1 = {
        let mut x = 1;
        x += 2
    };

    assert_eq!(v1, ());

    let v2 = {
        let mut x = 1;
        x += 2;
        ()
    };

    assert_eq!(v2, ());

    println!("Exercise 27: Success!");
}

// Exercise 28: Variable Binding and Copy
fn exercise_28() {
    let x = 3;
    let v = x;

    assert_eq!(v, 3);

    println!("Exercise 28: Success!");
}

// Exercise 29: Functions and Return Values
fn exercise_29() {
    let s = sum(1, 2);

    assert_eq!(s, 3);

    println!("Exercise 29: Success!");
}

// Exercise 30: Passing Variables to Functions
fn exercise_30() {
    let (x, y) = (1, 2);
    let s = sum(x, y);

    assert_eq!(s, 3);

    println!("Exercise 30: Success!");
}

fn sum(x: i32, y: i32) -> i32 {
    x + y
}

// Exercise 31: Unit Return Type
fn exercise_31() {
    print();

    println!("Exercise 31: Success!");
}

fn print() {
    println!("Success!");
}

// Exercise 32: Never Type (!)

fn exercise_32() {
    never_return();
    println!("Failed!");
}

fn never_return() -> ! {
    panic!("sorry bro");
}

fn never_return_loop() -> ! {
    loop {}
}

// Exercise 33: Diverging Functions & Never Type

fn exercise_33() {
    println!("Success!");
}

fn get_option(tp: u8) -> Option<i32> {
    match tp {
        1 => {
            println!("first one");
        }
        _ => {
            println!("default one");
        }
    };

    never_return_fn()
}

fn never_return_fn() -> ! {
    // loop {};
    // std::process::exit(1);
    // panic!("i think it will not run correctlly");
}

// Exercise 34: Never Type in Match Expressions

fn exercise_34() {
    let b = false;

    let _v = match b {
        true => 1,
        false => {
            println!("Success!");
            panic!("we have no value for `false`, but we can panic");
        }
    };

    println!("Exercise Failed if printing out this line!");
}// Exercise 35: Immutable Borrowing

fn exercise_35() {
    let x = String::from("Hello world");
    let y = &x;

    println!("{}, {}", x, y);
}

// Exercise 36: Ownership Transfer & Returning Ownership

fn exercise_36() {
    let s1 = String::from("Hello world");
    let s2 = take_ownership(s1);

    println!("{}", s2);
}

fn take_ownership(s: String) -> String {
    println!("{}", s);
    s
}

// Exercise 37: String, Bytes & Borrowing

fn exercise_37() {
    let s = give_ownership();
    println!("{}", s);
}

fn give_ownership() -> String {
    let s = String::from("Hello world");
    let _s = s.as_bytes();
    s
}

// Exercise 38: Borrowing and Returning String Slices

fn exercise_38() {
    let s = String::from("Hello World");

    print_str(&s);

    println!("{}", s);
}

fn print_str(s: &String) -> &str {
    println!("{}", s);
    s.as_str()
}

// Exercise 39: Copy Trait & Tuple

fn exercise_39() {
    let x = (1, 2, (), "hello");
    let y = x;

    println!("{:?}, {:?}", x, y);
}

// Exercise 40: Ownership & Mutability

fn exercise_40() {
    let s = String::from("Hello ");

    let mut s1 = s;

    s1.push_str("World!");

    println!("Exercise 40: Success!");
    println!("{}", s1);
}

// Exercise 41: Box, Heap Allocation & Clone

fn exercise_41() {
    let x = Box::new(5);

    let mut y = x.clone();

    *y = 4;

    assert_eq!(*x, 5);

    println!("Exercise 41: Success!");
}

// Exercise 42: Partial Move in Tuples

fn exercise_42() {
    let t = (String::from("hello"), String::from("world"));

    let _s = t.0;

    println!("{:?}", t.1);
}

// Exercise 43: Borrowing with ref in Tuple Destructuring

fn exercise_43() {
    let t = (String::from("hello"), String::from("world"));

    let (ref s1, ref s2) = t;

    println!("{:?}, {:?}, {:?}", s1, s2, t);
}

// Exercise 44: References & Memory Addresses

fn exercise_44() {
    let x = 5;
    let p = &x;

    println!("the memory address of x is {:p}", p);
}

// Exercise 45: Dereferencing

fn exercise_45() {
    let x = 5;
    let y = &x;

    assert_eq!(5, *y);

    println!("Exercise 45: Success!");
}

// Exercise 46: Immutable Borrowing

fn exercise_46() {
    let mut s = String::from("hello, ");

    borrow_object(&s);

    println!("Exercise 46: Success!");
}

fn borrow_object(s: &String) {}

// Exercise 47: Mutable Borrowing

fn exercise_47() {
    let mut s = String::from("hello, ");

    push_str(&mut s);

    println!("Exercise 47: Success!");
}

fn push_str(s: &mut String) -> String {
    s.push_str("world");
    s.to_string()
}

// Exercise 48: Mutable References

fn exercise_48() {
    let mut s = String::from("hello, ");

    let p = &mut s;

    p.push_str("world");

    println!("Exercise 48: Success!");
}


// Exercise 49: Reference vs ref Pattern

fn exercise_49() {
    let c = '中';

    let r1 = &c;
    let ref r2 = c;

    assert_eq!(*r1, *r2);

    assert_eq!(get_addr(r1), get_addr(r2));

    println!("Exercise 49: Success!");
    println!("{:?}", get_addr(r1));
    println!("{:?}", get_addr(r2));
}

fn get_addr(r: &char) -> String {
    format!("{:p}", r)
}


// Exercise 50: Multiple Immutable References

fn exercise_50() {
    let s = String::from("hello");

    let r1 = &s;
    let r2 = &s;

    println!("{}, {}", r1, r2);

    println!("Exercise 50: Success!");
}
