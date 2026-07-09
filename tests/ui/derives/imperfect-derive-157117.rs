#[derive(Debug)]
struct S<T>(T);

struct X;

fn main() {
    println!("{:?}", S(X)); //~ ERROR
}
