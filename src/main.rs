use tailcut::run;
fn main() {
    let res = run();
    match res {
        Ok(path) => println!("Saved to {}", path.display()),
        Err(e) => eprintln!("Some error: {e}"),
    }
}
