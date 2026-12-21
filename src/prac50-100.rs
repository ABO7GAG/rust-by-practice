fn main() {
    println!("here i will make the exercises from 51 t0 100\nenjoy...\n");
    exercise_51();
}

// exercise 51
fn exercise_51() {
    let mut s = String::from("hello, ");

    borrow_object(&mut s);

    println!("Exercise 51: Success!");
}

fn borrow_object(s: &mut String) {}

