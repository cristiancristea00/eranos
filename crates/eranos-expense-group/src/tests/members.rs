//! The members of a group. An archived member who joined a new expense, a
//! member removed while an entry names them, or a stranger taken for a member
//! would leave entries that name someone the group does not hold, or who can
//! no longer be asked.

use super::*;

/// Members are listed in the order they were built, a replacement keeps a
/// member's identifier, and the same member is added only once.
#[test]
fn members_are_added_replaced_and_listed_in_creation_order() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let ids: Vec<MemberId> = group.members().map(Member::id).collect();

    assert_eq!(ids, vec![ana, bob, carol]);
    assert!(ana < bob && bob < carol);

    // Replacing returns the previous details.
    let robert = group
        .member(bob)
        .unwrap()
        .to_builder()
        .first_name("Robert")
        .build()
        .unwrap();
    let previous = group.replace_member(robert).unwrap();

    assert_eq!(previous.first_name(), "Bob");
    assert_eq!(group.member(bob).map(Member::first_name), Some("Robert"));

    // The same member is added once, under its own identifier.
    let dan = person("Dan");
    assert_eq!(group.add_member(dan.clone()), Ok(dan.id()));

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::DuplicateMember(dan.id()),
        |group| group.add_member(dan),
    );

    // A member the group does not have cannot be replaced.
    let eve = person("Eve");
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(eve.id()),
        |group| group.replace_member(eve.clone()),
    );

    assert_eq!(group.member(eve.id()), None);
}

/// Archiving keeps a member's history and balance but keeps them out of new
/// expenses, while transfers and replacements that keep them in their role
/// still work; a replacement that made an archived participant a payer, or
/// an archived payer a participant, would give them a new part in an
/// expense they can no longer be asked about.
#[test]
fn an_archived_member_keeps_history_but_joins_no_new_expense() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let dinner = group
        .add_expense(shared("30.00", ana, &[ana, bob, carol]))
        .unwrap();
    let lunch = group
        .add_expense(shared("10.00", ana, &[ana, bob]))
        .unwrap();
    let coffee = group
        .add_expense(shared("6.00", carol, &[ana, bob]))
        .unwrap();

    group.archive_member(carol).unwrap();
    group.archive_member(carol).unwrap();

    assert_eq!(group.is_archived(carol), Some(true));

    // New details keep her archived.
    let renamed = group
        .member(carol)
        .unwrap()
        .to_builder()
        .last_name("Ionescu")
        .build()
        .unwrap();
    group.replace_member(renamed).unwrap();

    assert_eq!(group.is_archived(carol), Some(true));

    // A new expense with Carol is refused.
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.add_expense(shared("5.00", ana, &[ana, carol])),
    );

    // Replacing an expense she was in may keep her in her role: a
    // participant of the dinner, the payer of the coffee.
    let dearer = edited_expense(&group, dinner, |builder| builder.cost(eur("36.00")));
    group.replace_expense(dearer).unwrap();

    let pricier = edited_expense(&group, coffee, |builder| builder.cost(eur("7.00")));
    group.replace_expense(pricier).unwrap();

    // It cannot move her to the other role.
    let paid_by_her = edited_expense(&group, dinner, |builder| builder.paid_by(carol));
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.replace_expense(paid_by_her),
    );
    let shared_with_her = edited_expense(&group, coffee, |builder| {
        builder.split(Split::equal([ana, bob, carol]))
    });
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.replace_expense(shared_with_her),
    );

    // Replacing one she was not in cannot add her.
    let with_her = edited_expense(&group, lunch, |builder| {
        builder.split(Split::equal([ana, bob, carol]))
    });
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::ArchivedMember(carol),
        |group| group.replace_expense(with_her),
    );
    group.remove_expense(lunch).unwrap();

    // She can still settle up.
    group.add_transfer(transfer(carol, ana, "5.00")).unwrap();

    assert_eq!(
        group.summary().member(carol).balance(),
        eranos_ledger::Balance::Settled
    );

    // Unarchived, she joins expenses again.
    group.unarchive_member(carol).unwrap();
    group
        .add_expense(shared("5.00", ana, &[ana, carol]))
        .unwrap();

    assert_eq!(group.ledger, rebuilt(&group));
}

/// A referenced member cannot be removed, and the error lists what still
/// references them; an unreferenced one can.
#[test]
fn only_an_unreferenced_member_can_be_removed() {
    let Trip {
        mut group,
        ana,
        bob,
        carol,
    } = trip();
    let dinner = group
        .add_expense(shared("20.00", ana, &[ana, bob]))
        .unwrap();
    let repayment = group.add_transfer(transfer(bob, carol, "1.00")).unwrap();

    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MemberInUse {
            member: bob,
            expenses: vec![dinner],
            transfers: vec![repayment],
        },
        |group| group.remove_member(bob),
    );
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::MemberInUse {
            member: carol,
            expenses: vec![],
            transfers: vec![repayment],
        },
        |group| group.remove_member(carol),
    );

    // Once the transfer is gone, Carol can be removed.
    group.remove_transfer(repayment).unwrap();

    assert_eq!(
        group
            .remove_member(carol)
            .map(|member| member.first_name().to_owned()),
        Ok("Carol".to_owned())
    );

    let stranger = MemberId::new("stranger").unwrap();
    assert_unchanged(
        &mut group,
        &ExpenseGroupError::UnknownMember(stranger),
        |group| group.remove_member(stranger),
    );
}

/// Archiving or unarchiving someone who is not a member is an error, not a
/// silent no-op that would hide a stale identifier.
#[test]
fn only_members_are_archived_or_unarchived() {
    let Trip { mut group, .. } = trip();
    let stranger = MemberId::new("stranger").unwrap();
    let unknown = ExpenseGroupError::UnknownMember(stranger);

    assert_unchanged(&mut group, &unknown, |group| group.archive_member(stranger));
    assert_unchanged(&mut group, &unknown, |group| {
        group.unarchive_member(stranger)
    });
}

/// Only a member the group holds is archived or active: answering `false`
/// for a stranger would show an identifier the group does not hold as an
/// active member.
#[test]
fn only_a_member_the_group_holds_is_archived_or_active() {
    let Trip {
        mut group,
        ana,
        carol,
        ..
    } = trip();
    group.archive_member(carol).unwrap();

    assert_eq!(group.is_archived(ana), Some(false));
    assert_eq!(group.is_archived(carol), Some(true));
    assert_eq!(group.is_archived(MemberId::new("stranger").unwrap()), None);
}
