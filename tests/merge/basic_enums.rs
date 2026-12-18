use super::stub_strategies::*;
use merge_rs::Merge;

#[derive(Debug, Merge)]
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
    let l = MyEnum::Struct {
        x: "hi".to_string(),
        y: "hello".to_string(),
    };
    let r = MyEnum::Struct {
        x: "bye".to_string(),
        y: "later".to_string(),
    };

    let res = l.merge(&r).expect("merge to work");
    assert!(matches!(
        res,
        MyEnum::Struct { x, y } if x == "hibye" && y == "hello",
    ));
}

#[test]
fn test_tuple_enum_merge() {
    let l = MyEnum::Tuple(41);
    let r = MyEnum::Tuple(67);
    let res = l.merge(&r).expect("merge to work");
    assert!(matches!(res, MyEnum::Tuple(108)));
}

#[test]
fn test_unit_enum_merge() {
    let l = MyEnum::Unit;
    let r = MyEnum::Unit;
    let res = l.merge(&r).expect("merge to work");
    assert!(matches!(res, MyEnum::Unit));
}

#[test]
fn test_mixed_variants() {
    let l = MyEnum::Tuple(111);
    let r = MyEnum::Unit;
    let res = l.merge(&r);
    assert!(res.is_err_and(|e| format!("{e}") == "cannot merge different enum variants"));
}
