use super::stub_strategies::*;
use merge_rs::Merge;

#[derive(Debug, PartialEq, Merge)]
struct StringType(#[merge_field(strategy = concat_string)] String);

#[derive(Debug, Merge)]
struct GenericNamedStruct<A: std::ops::Add<Output = A> + Copy, B: Merge> {
    // This field would contain a type that doesn't have a Merge impl
    // like a usize or String. This means allowing a strategy to be
    // defined.
    #[merge_field(strategy = sum)]
    strategy_field: A,

    // This field should allow any type that has a Merge implementation
    // already. This trait bound is not automatically generated in the
    // derive macro; value explict code over magic code.
    mergable_field: B,
}

#[test]
fn test_generic_named_struct() {
    let lhs = GenericNamedStruct {
        strategy_field: 100,
        mergable_field: StringType(String::from("hello")),
    };

    let rhs = GenericNamedStruct {
        strategy_field: 11,
        mergable_field: StringType(String::from(", world!")),
    };

    let actual = lhs.merge(&rhs).expect("merge should be successful");
    assert_eq!(actual.strategy_field, 111);
    assert_eq!(
        actual.mergable_field,
        StringType(String::from("hello, world!"))
    );
}

#[derive(Debug, Merge)]
struct GenericTupleStruct<A: PartialOrd + Copy, B: Merge>(#[merge_field(strategy = max)] A, B);

#[test]
fn test_generic_tuple_struct() {
    let lhs = GenericTupleStruct(67, StringType(String::from("good")));
    let rhs = GenericTupleStruct(41, StringType(String::from(" night")));
    let actual = lhs.merge(&rhs).expect("merge should be successful");
    assert_eq!(actual.0, 67);
    assert_eq!(actual.1, StringType(String::from("good night")));
}
