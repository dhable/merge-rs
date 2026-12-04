use super::stub_strategies::*;

#[derive(Debug, merge_rs::Merge)]
struct NameStruct {
    #[merge_field(strategy = sum)]
    field: u64,
}

#[derive(Debug, merge_rs::Merge)]
struct TupleStruct(#[merge_field(strategy = max)] u64);

#[derive(Debug, merge_rs::Merge)]
struct UnitStruct;

#[test]
fn test_named_struct() {
    let lhs = NameStruct { field: 1 };
    let rhs = NameStruct { field: 2 };
    let actual = ::merge_rs::Merge::merge(&lhs, &rhs).expect("merge should be successful");
    assert_eq!(actual.field, 3);
}

#[test]
fn test_tuple_struct() {
    let lhs = TupleStruct(23);
    let rhs = TupleStruct(22);
    let actual = ::merge_rs::Merge::merge(&lhs, &rhs).expect("merge should be successful");
    assert_eq!(actual.0, 23);
}

#[test]
fn test_unit_struct() {
    let lhs = UnitStruct;
    let rhs = UnitStruct;
    let _ = ::merge_rs::Merge::merge(&lhs, &rhs).expect("merge should be successful");
}
