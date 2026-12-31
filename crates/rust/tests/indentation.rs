use wit_bindgen_core::wit_parser::Resolve;
use wit_bindgen_core::{Files, WorldGenerator};

/// Indentation in unformatted output should return to its previous level after
/// each function, rather than growing over the course of the file.
#[test]
fn indentation_does_not_accumulate() {
    let mut wit = String::from(
        "package a:b;
        world w { import i; }
        interface i {
            record r { x: option<u32> }
        ",
    );
    for i in 0..40 {
        wit.push_str(&format!(
            "func-a{i}: func(a: list<option<u32>>, b: list<option<r>>);\n"
        ));
    }
    wit.push_str("}");

    let mut resolve = Resolve::default();
    let pkg = resolve.push_str("test.wit", &wit).unwrap();
    let world = resolve.select_world(&[pkg], None).unwrap();
    let mut files = Files::default();
    wit_bindgen_rust::Opts::default()
        .build()
        .generate(&mut resolve, world, &mut files)
        .unwrap();

    let (_, contents) = files.iter().next().unwrap();
    let contents = std::str::from_utf8(contents).unwrap();
    let mut max_indent = 0;
    for line in contents.lines() {
        max_indent = max_indent.max(line.len() - line.trim_start().len());
    }
    assert!(max_indent <= 60, "max indentation was {max_indent}");
}
