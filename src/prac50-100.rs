fn main() {
    println!("here i will make the exercises from 51 t0 100\nenjoy...\n");
    exercise_51();
    exercise_52();
    exercise_53();
    exercise_54();
    exercise_55();
    exercise_56();
    exercise_57();
    exercise_58();
    exercise_59();
    exercise_60();
    exercise_61();
    exercise_62();
    exercise_63();
    exercise_64();
    exercise_65();
    exercise_66();
    exercise_67();
    exercise_68();
    exercise_69();
    exercise_70();
    exercise_71();
    exercise_72();
    exercise_73();
    exercise_74();
    exercise_75();
    exercise_76();
    exercise_77();
    exercise_78();
    exercise_79();
    exercise_80();
    exercise_81();
    exercise_82();
    exercise_83();
    exercise_84();
    exercise_85();
    exercise_86();
    exercise_87();
    exercise_88();
    exercise_89();
    exercise_90();
    exercise_91();
    exercise_92();
    exercise_93();
    exercise_94();
    exercise_95();
    exercise_96();
    exercise_97();
    exercise_98();
    exercise_99();
    exercise_100();
}

// exercise 51
fn exercise_51() {
    let mut s = String::from("hello, ");

    borrow_object(&mut s);

    println!("Exercise 51: Success!");
}

fn borrow_object(s: &mut String) {}

// exercise 52
fn exercise_52() {
    let mut s = String::from("hello, ");

    let r1 = &mut s;
    r1.push_str("world");
    let r2 = &mut s;
    r2.push_str("!");

    //println!("{}", r1);

    println!("Exercise 52: Success!");
}


// exercise 53
fn exercise_53() {
    let mut s = String::from("hello, ");

    let r1 = &mut s;
    let r2 = &mut s;
    let r3 = r1;

    // Add one line below to make a compiler error: cannot borrow `s` as mutable more than once at a time
    // You can't use r1 and r2 at the same time

    println!("Exercise 53: Success!");
}

// exercise 54
fn exercise_54() {
    let s: &str = "hello, world";

    println!("Exercise 54: Success!");
}

// exercise 55
fn exercise_55() {
    let s: &str = "hello, world".into();
    greetings(s);

    println!("Exercise 55: Success!");
}

fn greetings(s: &str) {
    println!("{}", s);
}

// exercise 56
fn exercise_56() {
    let mut s = String::from("");
    s.push_str("hello, world");
    s.push('!');

    assert_eq!(s, "hello, world!");

    println!("Exercise 56: Success!");
}

// exercise 57
fn exercise_57() {
    let mut s = String::from("hello");
    s.push(',');
    s.push_str(" world");
    s += "!";

    println!("{}", s);

    println!("Exercise 57: Success!");
}

// exercise 58
fn exercise_58() {
    let s = String::from("I like dogs");
    // Allocate new memory and store the modified string there
    let s1 = s.replace("dogs", "cats");

    assert_eq!(s1, "I like cats");

    println!("Exercise 58: Success!");
}

// exercise 59
fn exercise_59() {
    let s1 = String::from("hello,");
    let s2 = String::from("world!");
    let s3 = s1 + &s2;
    assert_eq!(s3, "hello,world!");
    println!("Exercise 59: Success!");
}

// exercise 60
fn exercise_60() {
    let s = "hello, world";
    greetings(s.to_string());

    println!("Exercise 60: Success!");
}

fn greetings(s: String) {
    println!("{}", s);
}

// exercise 61
fn exercise_61() {
    let s = "hello, world".to_string();
    let s1: &str = &s;

    println!("Exercise 61: Success!");
}

// exercise 62
fn exercise_62() {
    let s1 = String::from("hi,中国");
    let h = &s1[0..1];
    assert_eq!(h, "h");

    let h1 = &s1[3..6];
    assert_eq!(h1, "中");

    println!("Exercise 62: Success!");
}

// exercise 63
fn exercise_63() {
    for c in "你好，世界".chars() {
        println!("{}", c)
    }

    println!("Exercise 63: Success!");
}


// exercise 64
fn exercise_64() {
    // Fill the blank with proper array type
    let arr: [i32; 5] = [1, 2, 3, 4, 5];

    // Modify the code below to make it work
    assert!(arr.len() == 5);

    println!("Exercise 64: Success!");
}


