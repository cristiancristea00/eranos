//! Loading a saved group. A file of a later release reported as damaged, a
//! damaged one that loaded, or a cancelled load that read on would leave an
//! app with the wrong message, or with a group it gave up on.

use std::assert_matches;
use std::pin::pin;
use std::task::{Context, Poll, Waker};

use eranos::MemberId;
use eranos::cooperative::block_on;

use super::*;
use crate::ExpenseGroupFailure;

/// Whether `future` may move to another thread and outlive its caller, as
/// every binding's executor needs.
const fn assert_send_and_static<Call: Future + Send + 'static>(_call: &Call) {}

/// A file of a later release would read as damaged rather than as one the
/// app must be updated for: whatever its shape and wherever its `format`
/// stands, such as after the keys a tool sorted, the format is what is
/// reported, and a file of this format with a wrong shape is damaged.
#[test]
fn a_saved_group_of_another_format_names_it_wherever_the_key_stands() {
    for json in [
        r#"{"format":5,"members":"of a later release"}"#,
        r#"{"members":"of a later release","format":5}"#,
        r#"{"currency":{"code":"EUR"},"expenses":7,"format":5}"#,
    ] {
        for refusal in [
            ExpenseGroupHandle::load(json).unwrap_err(),
            block_on(ExpenseGroupHandle::load_async(json.into(), None)).unwrap_err(),
        ] {
            assert_matches!(
                refusal,
                EranosError::ExpenseGroup {
                    failure: ExpenseGroupFailure::UnsupportedFormat { format: 5 },
                    ..
                },
                "{json}"
            );
        }
    }

    // The fault of an empty text, too, has a line and a column.
    assert_matches!(
        ExpenseGroupHandle::load(""),
        Err(EranosError::InvalidJson {
            line: 1,
            column: 1,
            ..
        })
    );

    for json in [
        r#"{"members":7,"format":4}"#,
        r#"{"members":7}"#,
        r#"{"members":7,"format":"5"}"#,
    ] {
        assert_matches!(
            ExpenseGroupHandle::load(json),
            Err(EranosError::InvalidJson { .. }),
            "{json}"
        );
    }
}

/// A load cancelled before it starts would still read the whole file, and
/// report a damaged one where the app asked for nothing.
#[test]
fn a_cancelled_load_reads_nothing() {
    let cancelled = Arc::new(Cancellation::new());
    cancelled.cancel();

    for json in [flat().handle.save(), "{".to_owned()] {
        assert_matches!(
            block_on(ExpenseGroupHandle::load_async(
                json,
                Some(Arc::clone(&cancelled))
            )),
            Err(EranosError::Cancelled { .. })
        );
    }
}

/// A load cancelled while it replays a long file would go on to the end, and
/// hand the app a group it gave up on.
#[test]
fn a_load_cancelled_at_a_yield_stops_there() {
    let members: Vec<String> = (0..1_100)
        .map(|number| format!(r#"{{"id":"member-{number:04}","first_name":"Ana"}}"#))
        .collect();
    let json = format!(
        r#"{{"format":4,"id":"group","name":"Crowd","currency":"EUR","members":[{}],"archived":[],"categories":[],"expenses":[],"transfers":[]}}"#,
        members.join(",")
    );
    let cancellation = Arc::new(Cancellation::new());
    let mut loading = pin!(ExpenseGroupHandle::load_async(
        json.clone(),
        Some(Arc::clone(&cancellation))
    ));
    let mut context = Context::from_waker(Waker::noop());

    // The first 1 024 members are replayed before the load yields.
    assert_matches!(loading.as_mut().poll(&mut context), Poll::Pending);

    cancellation.cancel();
    assert_matches!(
        loading.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::Cancelled { .. }))
    );

    // The same file loads when nothing cancels it.
    assert_eq!(
        block_on(ExpenseGroupHandle::load_async(json, None)).map(|group| group.members().len()),
        Ok(1_100)
    );
}

/// A saved group would load another way in the two forms, a text that is
/// not the saved form or a saved group the library refuses would load, or
/// the asynchronous load could not move to another thread.
#[test]
fn a_saved_group_loads_alike_in_both_forms() {
    let flat = flat();
    let json = flat.handle.save();

    assert_eq!(
        ExpenseGroupHandle::load(&json).map(|group| group.save()),
        Ok(json.clone())
    );

    let loading = ExpenseGroupHandle::load_async(json.clone(), None);
    assert_send_and_static(&loading);

    assert_eq!(
        block_on(loading).map(|group| group.save()),
        Ok(json.clone())
    );

    // One of Ana's references names a member the group does not hold.
    let tampered = json.replacen(
        &flat.ana,
        &MemberId::new("member-9").unwrap().to_string(),
        1,
    );
    let refusals = [
        ExpenseGroupHandle::load("{").unwrap_err(),
        block_on(ExpenseGroupHandle::load_async("{".into(), None)).unwrap_err(),
        ExpenseGroupHandle::load(&tampered).unwrap_err(),
        block_on(ExpenseGroupHandle::load_async(tampered, None)).unwrap_err(),
    ];

    assert_matches!(
        refusals,
        [
            EranosError::InvalidJson { .. },
            EranosError::InvalidJson { .. },
            EranosError::ExpenseGroup {
                failure: ExpenseGroupFailure::UnknownMember { .. },
                ..
            },
            EranosError::ExpenseGroup {
                failure: ExpenseGroupFailure::UnknownMember { .. },
                ..
            },
        ]
    );
}
