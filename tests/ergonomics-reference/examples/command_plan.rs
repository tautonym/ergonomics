use ergonomics_reference::command_plan::{prepare_after_builder, prepare_builder};
use std::future::Future;
use std::task::{Context, Poll, Waker};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let scope = String::from("events");
    let plan = prepare_builder::<u16>()
        .scope(scope.as_str())
        .commands([1, 2])
        .encode(|id| format!("publish-{id}"))
        .call()?;
    assert_eq!(plan.commands(), ["publish-1", "publish-2"]);

    let follow_up = ready(
        prepare_after_builder::<u16>()
            .scope(scope.as_str())
            .ready(std::future::ready(()))
            .commands([3])
            .encode(|id| format!("publish-{id}"))
            .call(),
    )?;
    assert_eq!(follow_up.commands(), ["publish-3"]);
    println!(
        "{} commands prepared for {}",
        plan.commands().len(),
        plan.scope()
    );
    Ok(())
}

fn ready<F: Future>(future: F) -> F::Output {
    let mut future = std::pin::pin!(future);
    match future
        .as_mut()
        .poll(&mut Context::from_waker(Waker::noop()))
    {
        Poll::Ready(output) => output,
        Poll::Pending => panic!("the supplied prerequisite must be immediately ready"),
    }
}
