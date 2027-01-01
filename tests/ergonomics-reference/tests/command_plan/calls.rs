use ergonomics_reference::command_plan::{prepare, prepare_builder, PlanError, DEFAULT_LIMIT};
use std::cell::Cell;

struct Counted<'a> {
    conversions: &'a Cell<usize>,
}

impl IntoIterator for Counted<'_> {
    type Item = u16;
    type IntoIter = std::array::IntoIter<u16, 2>;

    fn into_iter(self) -> Self::IntoIter {
        self.conversions.set(self.conversions.get() + 1);
        [1, 2].into_iter()
    }
}

#[test]
fn named_preparation_matches_direct_calls_and_borrows_the_scope() {
    let scope = String::from("events");
    let expected = prepare(scope.as_str(), [2_u16, 1], |id| format!("publish-{id}"), 8);
    let plan = prepare_builder::<u16>()
        .encode(|id| format!("publish-{id}"))
        .commands([2, 1])
        .scope(scope.as_str())
        .call()
        .unwrap();
    assert_eq!(Ok(&plan), expected.as_ref());
    assert!(std::ptr::eq(plan.scope(), scope.as_str()));
    assert_eq!(plan.commands(), ["publish-2", "publish-1"]);
}

#[test]
fn abandoned_named_inputs_do_not_convert_iterators_or_invoke_encoders() {
    let conversions = Cell::new(0);
    let encodes = Cell::new(0);
    let builder = prepare_builder::<u16>()
        .commands(Counted {
            conversions: &conversions,
        })
        .scope("events")
        .encode(|id| {
            encodes.set(encodes.get() + 1);
            id.to_string()
        });
    assert_eq!(conversions.get(), 0);
    assert_eq!(encodes.get(), 0);
    drop(builder);
    assert_eq!(conversions.get(), 0);
    assert_eq!(encodes.get(), 0);
}

#[test]
fn invalid_scope_and_zero_limit_reject_before_iterator_conversion() {
    let conversions = Cell::new(0);
    let make = || Counted {
        conversions: &conversions,
    };
    assert_eq!(
        prepare_builder::<u16>()
            .scope(" \t")
            .commands(make())
            .encode(|id| id.to_string())
            .call(),
        Err(PlanError::BlankScope)
    );
    assert_eq!(
        prepare_builder::<u16>()
            .scope("events")
            .commands(make())
            .encode(|id| id.to_string())
            .limit(0)
            .call(),
        Err(PlanError::ZeroLimit)
    );
    assert_eq!(conversions.get(), 0);
}

#[test]
fn limit_bounds_iteration_and_rejects_excess_before_encoding() {
    let consumed = Cell::new(0);
    let encoded = Cell::new(0);
    let commands = (0_u16..).inspect(|_| consumed.set(consumed.get() + 1));
    let result = prepare_builder::<u16>()
        .scope("events")
        .commands(commands)
        .encode(|id| {
            encoded.set(encoded.get() + 1);
            id.to_string()
        })
        .limit(2)
        .call();
    assert_eq!(result, Err(PlanError::TooManyCommands { limit: 2 }));
    assert_eq!(consumed.get(), 3);
    assert_eq!(encoded.get(), 2);
}

#[test]
fn empty_or_blank_commands_return_errors_without_partial_plans() {
    assert_eq!(
        prepare_builder::<u16>()
            .scope("events")
            .commands([])
            .encode(|id| id.to_string())
            .call(),
        Err(PlanError::EmptyPlan)
    );
    let mut visited = Vec::new();
    let result = prepare_builder::<u16>()
        .scope("events")
        .commands([1, 2, 3])
        .encode(|id| {
            visited.push(id);
            if id == 2 {
                String::from(" ")
            } else {
                id.to_string()
            }
        })
        .call();
    assert_eq!(result, Err(PlanError::BlankCommand { index: 1 }));
    assert_eq!(visited, [1, 2]);
}

#[test]
fn default_and_explicit_limits_follow_the_authored_policy() {
    let default = prepare_builder::<usize>()
        .scope("events")
        .commands(0..DEFAULT_LIMIT)
        .encode(|id| id.to_string())
        .call()
        .unwrap();
    assert_eq!(default.commands().len(), DEFAULT_LIMIT);
    let larger = prepare_builder::<usize>()
        .scope("events")
        .commands(0..DEFAULT_LIMIT + 1)
        .encode(|id| id.to_string())
        .limit(DEFAULT_LIMIT + 1)
        .call()
        .unwrap();
    assert_eq!(larger.commands().len(), DEFAULT_LIMIT + 1);
}
