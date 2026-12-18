use super::stub_strategies::*;
use merge_rs::Merge;

#[derive(Debug, PartialEq, Merge)]
struct StringType(#[merge_field(strategy = concat_string)] String);

#[derive(Debug, Merge)]
enum GenericEnum<A: std::ops::Add<Output = A> + Copy, B: Merge> {
    Strategy {
        #[merge_field(strategy = sum)]
        strategy_field: A,
    },
    Nested(B),
}

#[test]
fn test_strategy_variant() {
    let lhs = GenericEnum::<i32, StringType>::Strategy {
        strategy_field: 100,
    };
    let rhs = GenericEnum::<i32, StringType>::Strategy {
        strategy_field: 222,
    };
    let res = lhs.merge(&rhs).expect("merge to succeed");
    assert!(matches!(res, GenericEnum::Strategy { strategy_field } if strategy_field == 322));
}

#[test]
fn test_nested_variant() {
    let lhs = GenericEnum::<i32, StringType>::Nested(StringType("hi".to_string()));
    let rhs = GenericEnum::<i32, StringType>::Nested(StringType(" 👋".to_string()));
    let res = lhs.merge(&rhs).expect("merge to succeed");
    assert!(matches!(res, GenericEnum::Nested(StringType(value)) if value == "hi 👋"));
}
