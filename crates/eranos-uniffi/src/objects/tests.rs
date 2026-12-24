//! A call takes its cancellation, or none, to the binding core: one lost on
//! the way would leave the call running after the app gave it up.

use super::*;

/// A cancellation that reached the core as another one would cancel nothing,
/// and a call without one, as the browser's are, would be refused.
#[test]
fn a_call_s_cancellation_is_the_one_it_was_given_or_none() {
    let cancellation = Cancellation::new();
    let crossed = shared(Some(Arc::clone(&cancellation))).unwrap();
    assert!(!crossed.is_cancelled());

    cancellation.cancel();
    assert!(crossed.is_cancelled());
    assert!(shared(None).is_none());
}
