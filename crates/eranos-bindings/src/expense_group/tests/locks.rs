//! The lock a handle shares between its calls. A trying call that waited, a
//! synchronous one that failed instead of waiting, or a cancelled one that
//! ran, changed the group, or kept the lock would freeze an app or change a
//! group after its caller gave up.

use std::assert_matches;
use std::pin::pin;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc;
use std::task::{Context, Poll, Wake, Waker};
use std::thread;
use std::time::Duration;

use eranos::cooperative::block_on;

use super::*;
use crate::ExpenseGroupFailure;

/// A task that counts how often it is woken.
#[derive(Default)]
struct Task {
    wakes: AtomicUsize,
}

impl Task {
    fn wakes(&self) -> usize {
        self.wakes.load(Ordering::Relaxed)
    }
}

impl Wake for Task {
    fn wake(self: Arc<Self>) {
        self.wakes.fetch_add(1, Ordering::Relaxed);
    }
}

/// A group of 1 100 expenses, so a currency change yields once, holding the
/// exclusive lock.
fn busy() -> ExpenseGroupHandle {
    let mut group = ExpenseGroup::builder("Office", CurrencyCode::EUR)
        .build()
        .unwrap();
    let ana = group
        .add_member(eranos::Member::builder("Ana").build().unwrap())
        .unwrap();
    let bob = group
        .add_member(eranos::Member::builder("Bob").build().unwrap())
        .unwrap();

    for _ in 0..1_100 {
        let amount = eranos::Money::from_minor_units(100, CurrencyCode::EUR);
        let split = eranos::Split::equal([ana, bob]);
        let expense = eranos::Expense::builder("Coffee", amount, ana, split, library_day())
            .build()
            .unwrap();

        group.add_expense(expense).unwrap();
    }

    ExpenseGroupHandle::from(group)
}

/// On wasm a synchronous call tries the lock instead of waiting for it. A
/// try that waited would freeze the page's one thread, and one that took the
/// lock from a call at its yield would let a change into a computation in
/// progress.
#[test]
fn trying_the_lock_is_busy_while_an_async_call_holds_it() {
    let waker = Waker::from(Arc::new(Task::default()));
    let mut context = Context::from_waker(&waker);

    let hub = owed_by_a_hub(16);
    let mut settling = pin!(hub.settlement_async(SettlementStrategy::MinimumTransfers, None));

    assert!(settling.as_mut().poll(&mut context).is_pending());

    // The settlement holds the shared lock at its yield: reads join it, and
    // a change may not.
    assert!(hub.try_read_lock().is_ok());
    assert_matches!(
        hub.try_write_lock(),
        Err(EranosError::ExpenseGroup {
            failure: ExpenseGroupFailure::Busy,
            ..
        })
    );

    let Poll::Ready(settlement) = settling.as_mut().poll(&mut context) else {
        panic!("the settlement did not complete after its one yield");
    };
    assert_eq!(
        settlement.map(|settlement| settlement.payments.len()),
        Ok(16)
    );
    assert!(hub.try_write_lock().is_ok());

    let busy = busy();
    let mut changing = pin!(busy.change_currency_async("RON".into(), vec![rate("EUR", "5")], None));

    assert!(changing.as_mut().poll(&mut context).is_pending());

    // The change holds the exclusive lock at its yield.
    assert_matches!(
        busy.try_read_lock(),
        Err(EranosError::ExpenseGroup {
            failure: ExpenseGroupFailure::Busy,
            ..
        })
    );
    assert_matches!(
        busy.try_write_lock(),
        Err(EranosError::ExpenseGroup {
            failure: ExpenseGroupFailure::Busy,
            ..
        })
    );

    assert_eq!(changing.as_mut().poll(&mut context), Poll::Ready(Ok(())));
    assert_eq!(busy.currency(), Currency::from(CurrencyCode::RON));
}

/// A synchronous call where a thread can sleep would fail, or read the
/// group halfway through a change, instead of waiting for the change to end.
#[test]
fn a_synchronous_call_waits_for_a_change_in_progress() {
    let waker = Waker::from(Arc::new(Task::default()));
    let mut context = Context::from_waker(&waker);

    let busy = busy();
    let mut changing = pin!(busy.change_currency_async("RON".into(), vec![rate("EUR", "5")], None));

    assert!(changing.as_mut().poll(&mut context).is_pending());

    let (sender, receiver) = mpsc::channel();
    let reading = thread::spawn(move || sender.send(busy.currency()));

    assert!(receiver.recv_timeout(Duration::from_millis(50)).is_err());
    assert_eq!(changing.as_mut().poll(&mut context), Poll::Ready(Ok(())));
    assert_eq!(receiver.recv(), Ok(Currency::from(CurrencyCode::RON)));

    reading.join().unwrap().unwrap();
}

/// A change cancelled while it waits for the lock would run once the lock
/// is free, after its caller gave it up, or keep its place in the queue, so
/// that every later change waited for it.
#[test]
fn a_change_cancelled_while_it_waits_changes_nothing() {
    let task = Arc::new(Task::default());
    let waker = Waker::from(Arc::clone(&task));
    let mut context = Context::from_waker(&waker);

    let handle = flat().handle;
    let reader = handle.read().unwrap();

    let cancellation = Arc::new(Cancellation::new());
    let mut adding =
        pin!(handle.add_member_async(new_member("Carol"), Some(Arc::clone(&cancellation))));
    let mut changing = pin!(handle.change_currency_async(
        "RON".into(),
        vec![rate("EUR", "5")],
        Some(Arc::clone(&cancellation))
    ));

    assert!(adding.as_mut().poll(&mut context).is_pending());
    assert!(changing.as_mut().poll(&mut context).is_pending());

    cancellation.cancel();

    assert_eq!(task.wakes(), 2);
    assert_eq!(
        adding.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::cancelled()))
    );
    assert_eq!(
        changing.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::cancelled()))
    );

    drop(reader);

    assert!(handle.try_write_lock().is_ok());
    assert_eq!(handle.members().len(), 2);
    assert_eq!(handle.currency(), Currency::from(CurrencyCode::EUR));
}

/// A call or a handle cancelled while a change holds the lock would still
/// run, or take the lock, once the change ends, after its caller gave it up.
#[test]
fn a_call_or_a_handle_cancelled_while_it_waits_ends_at_once() {
    let task = Arc::new(Task::default());
    let waker = Waker::from(Arc::clone(&task));
    let mut context = Context::from_waker(&waker);

    let handle = flat().handle;
    let change = handle.try_write_lock().unwrap();

    let cancellation = Arc::new(Cancellation::new());
    let mut naming = pin!(handle.name_async(Some(Arc::clone(&cancellation))));
    let mut settling =
        pin!(handle.settlement_async(SettlementStrategy::Greedy, Some(Arc::clone(&cancellation))));
    let mut reading = pin!(handle.read_async(Some(Arc::clone(&cancellation))));
    let mut writing = pin!(handle.write_async(Some(Arc::clone(&cancellation))));

    assert!(naming.as_mut().poll(&mut context).is_pending());
    assert!(settling.as_mut().poll(&mut context).is_pending());
    assert!(reading.as_mut().poll(&mut context).is_pending());
    assert!(writing.as_mut().poll(&mut context).is_pending());

    cancellation.cancel();

    assert_eq!(task.wakes(), 4);
    assert_eq!(
        naming.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::cancelled()))
    );
    assert_eq!(
        settling.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::cancelled()))
    );
    assert_matches!(
        reading.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::Cancelled { .. }))
    );
    assert_matches!(
        writing.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::Cancelled { .. }))
    );

    drop(change);

    // Once the change ends, a write handle that nobody cancelled takes the
    // lock, and releasing it frees the lock.
    drop(block_on(handle.write_async(None)).unwrap());

    assert!(handle.try_write_lock().is_ok());
}

/// A currency change cancelled at its yield would leave the group half in
/// the new currency, or keep the exclusive lock.
#[test]
fn a_currency_change_cancelled_at_its_yield_changes_nothing() {
    let waker = Waker::from(Arc::new(Task::default()));
    let mut context = Context::from_waker(&waker);

    let busy = busy();
    let before = busy.save();

    let cancellation = Arc::new(Cancellation::new());
    let mut changing = pin!(busy.change_currency_async(
        "RON".into(),
        vec![rate("EUR", "5")],
        Some(Arc::clone(&cancellation))
    ));

    assert!(changing.as_mut().poll(&mut context).is_pending());

    cancellation.cancel();

    assert_eq!(
        changing.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::cancelled()))
    );
    assert!(busy.try_write_lock().is_ok());
    assert_eq!(busy.save(), before);
}

/// A settlement cancelled at its yield would keep the shared lock, so that
/// every later change waited for it.
#[test]
fn a_settlement_cancelled_at_its_yield_releases_the_lock() {
    let waker = Waker::from(Arc::new(Task::default()));
    let mut context = Context::from_waker(&waker);

    let hub = owed_by_a_hub(16);
    let cancellation = Arc::new(Cancellation::new());
    let mut settling = pin!(hub.settlement_async(
        SettlementStrategy::MinimumTransfers,
        Some(Arc::clone(&cancellation))
    ));

    assert!(settling.as_mut().poll(&mut context).is_pending());

    cancellation.cancel();

    assert_eq!(
        settling.as_mut().poll(&mut context),
        Poll::Ready(Err(EranosError::cancelled()))
    );
    assert!(hub.try_write_lock().is_ok());
}
