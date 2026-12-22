use super::stub_strategies::*;
use merge_rs::MergeMut;

#[derive(Debug, PartialEq, MergeMut)]
struct StringType(#[merge_field(strategy = concat_string)] String);

#[derive(Debug, PartialEq, MergeMut)]
enum GenericNamedEnum<A: std::ops::AddAssign + Copy, B: MergeMut> {
    Field {
        #[merge_field(strategy = sum)]
        field: A,
    },
    Mergeable {
        field: B,
    },
}

#[test]
fn test_generic_named_struct_variants() {
    let mut lhs: GenericNamedEnum<usize, StringType> = GenericNamedEnum::Field { field: 100 };
    let rhs = GenericNamedEnum::Field { field: 11 };
    let () = lhs.merge_mut(&rhs).expect("merge_mut should be successful");
    assert_eq!(lhs, GenericNamedEnum::Field { field: 111 });
}

#[test]
fn test_generic_named_tuple_variants() {
    let mut lhs: GenericNamedEnum<usize, StringType> = GenericNamedEnum::Mergeable {
        field: StringType("hello".to_string()),
    };
    let rhs = GenericNamedEnum::Mergeable {
        field: StringType(" world".to_string()),
    };
    let () = lhs.merge_mut(&rhs).expect("merge_mut should be successful");
    assert_eq!(
        lhs,
        GenericNamedEnum::Mergeable {
            field: StringType("hello world".to_string())
        }
    );
}
