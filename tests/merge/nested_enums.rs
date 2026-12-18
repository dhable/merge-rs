use super::stub_strategies::*;
use merge_rs::Merge;

#[derive(Debug, Merge)]
struct NewType(#[merge_field(strategy = concat_string)] String);

#[derive(Debug, Merge)]
enum Primatives {
    Num {
        #[merge_field(strategy = max)]
        value: usize,
    },
    Boul(#[merge_field(strategy = xor)] bool),
}

#[derive(Debug, Merge)]
enum Nested {
    Struct(NewType),
    Enum(Primatives),
}

#[test]
fn test_nested_struct() {
    let lhs = Nested::Struct(NewType("hello ".to_string()));
    let rhs = Nested::Struct(NewType("world".to_string()));
    let res = lhs.merge(&rhs).expect("merge to succeed");
    assert!(matches!(res, Nested::Struct(NewType(val)) if val == "hello world"));
}

#[test]
fn test_nested_struct_enum() {
    let lhs = Nested::Enum(Primatives::Num { value: 41 });
    let rhs = Nested::Enum(Primatives::Num { value: 67 });
    let res = lhs.merge(&rhs).expect("merge to succeed");
    assert!(matches!(res, Nested::Enum(Primatives::Num { value }) if value == 67));
}

#[test]
fn test_nested_tuple_enum() {
    let lhs = Nested::Enum(Primatives::Boul(true));
    let rhs = Nested::Enum(Primatives::Boul(false));
    let res = lhs.merge(&rhs).expect("merge to succeed");
    assert!(matches!(res, Nested::Enum(Primatives::Boul(val)) if val));
}
