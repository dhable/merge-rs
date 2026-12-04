use super::stub_strategies::*;

#[derive(Debug, merge_rs::MergeMut)]
struct NameStruct {
    #[merge_field(strategy = sum)]
    field: u64,
}

#[derive(Debug, merge_rs::MergeMut)]
struct TupleStruct(#[merge_field(strategy = max)] u64);

#[derive(Debug, merge_rs::MergeMut)]
struct UnitStruct;

#[test]
fn test_named_struct() {
    let mut lhs = NameStruct { field: 1 };
    let rhs = NameStruct { field: 2 };
    let () = ::merge_rs::MergeMut::merge_mut(&mut lhs, &rhs).expect("merge should be successful");
    assert_eq!(lhs.field, 3);
    assert_eq!(rhs.field, 2);
}

#[test]
fn test_tuple_struct() {
    let mut lhs = TupleStruct(41);
    let rhs = TupleStruct(67);
    let () = ::merge_rs::MergeMut::merge_mut(&mut lhs, &rhs).expect("merge should be successful");
    assert_eq!(lhs.0, 67);
    assert_eq!(rhs.0, 67);
}

#[test]
fn test_unit_struct() {
    let mut lhs = UnitStruct;
    let rhs = UnitStruct;
    let () = ::merge_rs::MergeMut::merge_mut(&mut lhs, &rhs).expect("merge should be successful");
}
