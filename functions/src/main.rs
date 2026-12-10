fn main() {
    println!("Hello, world!");

    another_function(2.0, 'h');
}

fn another_function(value: f32, unit_label: char) {
    println!("The value of x is {value} in {unit_label}");
}
