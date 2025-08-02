use colored_macro::*;

fn main() {
    let a = "alpha";
    let b = "beta";
    let g = "gamma";
    let e = "epsilon";
    let t = "teta";
    println_colored!("{a} {c.ff0000.} {b} {g} {c..blue} {e} {c..} {t} {o}", o = "omega");
}
