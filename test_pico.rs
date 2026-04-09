fn main() {
    let args: Vec<_> = std::env::args_os().collect();
    let mut pico = pico_args::Arguments::from_vec(args[1..].to_vec());
    println!("a: {}", pico.contains("-a"));
    println!("b: {}", pico.contains("-b"));
    println!("c: {:?}", pico.opt_value_from_str::<_, String>("-c"));
    println!("remaining: {:?}", pico.finish());
}
