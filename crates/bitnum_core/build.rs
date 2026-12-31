use std::collections::BTreeSet;
use std::env;
use std::fmt::Write as _;
use std::fs;
use std::path::Path;

// 13 -> B<B<B<B<Z, 1>, 1>, 0>, 1>
fn bits_type(n: u64) -> String {
    if n == 0 {
        "Z".to_string()
    } else {
        format!("B<{}, {}>", bits_type(n >> 1), n & 1)
    }
}

// Acc * 256 + v
fn push_byte_expr(v: u8) -> String {
    let mut expr = String::from("Acc");
    let mut seen_one = false;

    for shift in (0..8).rev() {
        let bit = (v >> shift) & 1;
        if bit == 1 {
            expr = format!("B<{expr}, 1>");
            seen_one = true;
        } else if seen_one {
            expr = format!("B<{expr}, 0>");
        } else {
            expr = format!("<{expr} as Bits>::Double");
        }
    }
    expr
}

fn main() {
    println!("cargo::rerun-if-changed=build.rs");

    let out_dir = env::var_os("OUT_DIR").expect("OUT_DIR is not set");
    let out_path = Path::new(&out_dir);

    let max_dense = if env::var_os("CARGO_FEATURE_MAX_4096").is_some() {
        4096
    } else {
        1024
    };

    let mut nums = BTreeSet::new();
    nums.extend(0..=max_dense);
    for p in 11u32..=63 {
        nums.insert(1u64 << p);
    }
    for p in 4u32..=19 {
        nums.insert(10u64.pow(p));
    }

    let mut consts = String::with_capacity(64 * 1024);
    for n in nums {
        writeln!(consts, "pub type _{n} = {};", bits_type(n)).unwrap();
    }
    fs::write(out_path.join("consts.rs"), consts).expect("failed to write consts.rs");

    let mut byte_push = String::with_capacity(32 * 1024);
    for v in 0u8..=255 {
        let out = push_byte_expr(v);
        writeln!(
            byte_push,
            "impl<Acc: Bits> PushByte<Acc> for Byte<{v}> {{\n    type Out = {out};\n}}"
        )
        .unwrap();
    }
    fs::write(out_path.join("byte_push.rs"), byte_push).expect("failed to write byte_push.rs");
}
