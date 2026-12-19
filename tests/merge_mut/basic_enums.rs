use super::stub_strategies::*;
use merge_rs::MergeMut;

#[derive(Debug, MergeMut)]
enum MyEnum {
    Struct {
        #[merge_field(strategy = concat_string)]
        x: String,
        #[merge_field(skip)]
        y: String,
    },
    Tuple(#[merge_field(strategy = sum)] usize),
    Unit,
}

#[test]
fn test_struct_enum_merge() {
    let mut l = MyEnum::Struct {
        x: "hi".to_string(),
        y: "hello".to_string(),
    };
    let r = MyEnum::Struct {
        x: "bye".to_string(),
        y: "later".to_string(),
    };

    let () = l.merge_mut(&r).expect("merge to work");
    assert!(matches!(
        l,
        MyEnum::Struct { x, y } if x == "hibye" && y == "hello",
    ));
}

#[test]
fn test_tuple_enum_merge() {
    let mut l = MyEnum::Tuple(41);
    let r = MyEnum::Tuple(67);
    let () = l.merge_mut(&r).expect("merge to work");
    assert!(matches!(l, MyEnum::Tuple(108)));
}

#[test]
fn test_unit_enum_merge() {
    let mut l = MyEnum::Unit;
    let r = MyEnum::Unit;
    let () = l.merge_mut(&r).expect("merge to work");
    assert!(matches!(l, MyEnum::Unit));
}

#[test]
fn test_mixed_variants() {
    let mut l = MyEnum::Tuple(111);
    let r = MyEnum::Unit;
    let res = l.merge_mut(&r);
    assert!(res.is_err_and(|e| format!("{e}") == "cannot merge different enum variants"));
}
