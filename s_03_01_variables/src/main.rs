fn main() {
    let x = 5;
    println!("xの値は{x}です");
    let x = x + 1;
    println!("xの値は{x}です");

    {
        let x = x * 2;
        println!("xの値は{x}です");
    }

    println!("xの値は{x}です");
}
