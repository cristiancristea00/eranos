// The group, in both forms of every call. A call that answered another way than the group holds,
// a change that did not take effect, or an asynchronous form that differed from its synchronous
// twin would show an app one group from a background task and another from its main thread.

@testable private import Eranos
private import Testing

/// A read that answered another way than the group holds would show an app entries, totals,
/// or plans the group does not have, or a member it does not hold as archived or active.
@Test
private func everySynchronousReadAnswersWhatTheGroupHolds() throws {
    let flat: Flat = try .init()
    let group = flat.group

    #expect(!group.id.rawValue.isEmpty)

    let categories = group.categories()
    #expect(["Uncategorised", "Food"] == categories.map(\.name))
    #expect(try group.category(withID: flat.food) == categories[1])
    #expect(group.currency == flat.euro)

    let expenses = group.expenses()
    #expect(["Dinner"] == expenses.map(\.name))
    #expect(try group.expense(withID: flat.dinner) == expenses.first)

    let shares = try #require(try group.shares(of: flat.dinner))
    #expect(shares.members.map(\.share) == [flat.euros(1_500), flat.euros(1_500)])
    #expect(shares.total == flat.euros(3_000))
    #expect(shares.tip == flat.euros(0))
    #expect(group.summary.totalSpent == flat.euros(3_000))

    let members = group.members()
    #expect(["Ana", "Bob"] == members.map(\.firstName))
    #expect(try group.member(withID: flat.ana) == members.first)
    #expect(try false == group.isArchived(flat.ana))
    #expect("Flat" == group.name)
    #expect("Rent" == group.note)
    #expect("pt-PT" == group.language?.description)

    for strategy in SettlementStrategy.allCases {
        let settlement = try group.settlement(by: strategy)
        // Two balances are well within the adaptive strategy's limit, so it settles them exactly.
        let computedBy: SettlementStrategy = .adaptive == strategy ? .minimumTransfers : strategy

        #expect(settlement.strategy == computedBy)
        #expect(settlement.payments.map(\.amount) == [flat.euros(500)])
    }

    let transfers = group.transfers()
    #expect(1 == transfers.count)
    #expect(try group.transfer(withID: flat.repayment) == transfers.first)
    #expect(try group.amount(of: flat.repayment) == flat.euros(1_000))

    let json = group.save()
    #expect(try ExpenseGroup.load(json).save() == json)
    #expect(try nil == group.member(withID: .init(rawValue: "nobody")))
    #expect(try nil == group.isArchived(.init(rawValue: "nobody")))
    #expect(throws: EranosError.id(.empty, detail: "an identifier must not be empty")) {
        try group.member(withID: .init(rawValue: ""))
    }
}

/// An asynchronous read that answered another way than its synchronous twin would show an app
/// one group from a background task and another from its main thread, and one that read a member
/// the group does not hold as archived or active would show a member who is not there.
@Test
private func everyAsynchronousReadAnswersAsItsSynchronousTwin() async throws {
    let flat: Flat = try .init()
    let group = flat.group
    let synchronous: Snapshot = try .init(of: flat)

    #expect(try await group.id() == synchronous.id)
    #expect(try await group.categories() == synchronous.categories)
    #expect(try await group.category(withID: flat.food) == synchronous.categories.last)
    #expect(try await group.currency() == flat.euro)
    #expect(try await group.expenses() == synchronous.expenses)
    #expect(try await group.expense(withID: flat.dinner) == synchronous.expenses.first)
    #expect(try await group.shares(of: flat.dinner) == synchronous.shares)
    #expect(try await group.summary() == synchronous.summary)
    #expect(try await group.members() == synchronous.members)
    #expect(try await group.member(withID: flat.ana) == synchronous.members.first)
    #expect(try await false == group.isArchived(flat.ana))
    #expect(try await nil == group.isArchived(.init(rawValue: "nobody")))
    #expect(try await "Flat" == group.name())
    #expect(try await "Rent" == group.note())
    #expect(try await "pt-PT" == group.language()?.description)
    #expect(try await group.settlement(by: .greedy) == synchronous.settlement)
    #expect(try await group.transfers() == synchronous.transfers)
    #expect(try await group.transfer(withID: flat.repayment) == synchronous.transfers.first)
    #expect(try await group.amount(of: flat.repayment) == flat.euros(1_000))

    let json = try await group.save()
    #expect(json == synchronous.json)
    #expect(try await ExpenseGroup.load(json).save() == json)
}

/// What the synchronous reads answer, to compare the asynchronous ones with.
private struct Snapshot {
    fileprivate let id: ExpenseGroup.ID
    fileprivate let categories: [Category]
    fileprivate let expenses: [Expense]
    fileprivate let json: String
    fileprivate let members: [Member]
    fileprivate let settlement: SettlementPlan
    fileprivate let summary: Summary
    fileprivate let transfers: [Transfer]
    fileprivate let shares: ExpenseShares?

    fileprivate init(of flat: Flat) throws {
        self.id = flat.group.id
        self.categories = flat.group.categories()
        self.expenses = flat.group.expenses()
        self.json = flat.group.save()
        self.members = flat.group.members()
        self.settlement = try flat.group.settlement(by: .greedy)
        self.summary = flat.group.summary
        self.transfers = flat.group.transfers()
        self.shares = try flat.group.shares(of: flat.dinner)
    }
}

/// A change to categories or members that did not take effect, or returned another entry than
/// the one it replaced or removed, or a removed member who still read as archived or active,
/// would leave an app showing a group that is not there.
@Test
private func synchronousChangesToCategoriesAndMembersTakeEffect() throws {
    let flat: Flat = try .init()
    let group = flat.group
    let travel = try group.add(Category(name: "Travel"))
    var trips = try #require(try group.category(withID: travel))

    trips.name = "Trips"
    #expect(try "Travel" == group.replace(trips).name)
    #expect(try "Trips" == group.remove(travel).name)

    let carol = try group.add(Member(firstName: "Carol"))
    var popa = try #require(try group.member(withID: carol))

    popa.lastName = "Popa"
    #expect(try nil == group.replace(popa).lastName)

    try group.archive(carol)
    #expect(try true == group.isArchived(carol))

    try group.unarchive(carol)
    #expect(try false == group.isArchived(carol))
    #expect(try "Popa" == group.remove(carol).lastName)
    #expect(try nil == group.isArchived(carol))
    #expect(throws: EranosError.self) {
        try group.remove(flat.ana)
    }
}

/// A change to expenses, transfers, or the group's own details that did not take effect, or a
/// note that kept stray whitespace or stayed set after nil or blank text, would leave an app
/// showing a group that is not there.
@Test
private func synchronousChangesToEntriesAndDetailsTakeEffect() throws {
    let flat: Flat = try .init()
    let group = flat.group
    let lunch = try group.add(flat.expense("Lunch", paidBy: flat.bob, sharedBy: [flat.ana, flat.bob]))
    var lateLunch = try #require(try group.expense(withID: lunch))

    lateLunch.name = "Late lunch"
    #expect(try "Lunch" == group.replace(lateLunch).name)
    #expect(try "Late lunch" == group.remove(lunch).name)

    let payment = try group.add(Transfer(sender: flat.ana, receiver: flat.bob, cost: .local(flat.euros(500)), date: flat.day))
    var larger = try #require(try group.transfer(withID: payment))

    larger.cost = .local(flat.euros(700))
    #expect(try group.replace(larger).cost == .local(flat.euros(500)))
    #expect(try group.remove(payment).cost == .local(flat.euros(700)))

    try group.rename(to: "Home")
    #expect("Home" == group.name)

    group.changeNote(to: nil)
    #expect(nil == group.note)

    group.changeNote(to: " Bills\n")
    #expect("Bills" == group.note)

    group.changeNote(to: " ")
    #expect(nil == group.note)

    try group.changeLanguage(to: .init("ro"))
    #expect(try group.language == .init("ro"))

    try group.changeLanguage(to: nil)
    #expect(nil == group.language)

    let lei: CurrencyCode = try .init(code: "RON")
    try group.changeCurrency(to: lei, rates: [flat.euro: .init(parsing: "5")])
    #expect(nil == group.language)
}

/// An asynchronous change that did not take effect, or took another effect than its synchronous
/// twin, or a removed member who still read as archived or active, would leave the group in
/// another state than the app asked for.
@Test
private func asynchronousChangesTakeEffectAsTheirSynchronousTwinsDo() async throws {
    let flat: Flat = try .init()
    let group = flat.group
    let travel = try await group.add(Category(name: "Travel"))
    var trips = try #require(try await group.category(withID: travel))

    trips.name = "Trips"
    #expect(try await "Travel" == group.replace(trips).name)
    #expect(try await "Trips" == group.remove(travel).name)

    let carol = try await group.add(Member(firstName: "Carol"))
    var popa = try #require(try await group.member(withID: carol))

    popa.lastName = "Popa"
    #expect(try await nil == group.replace(popa).lastName)

    try await group.archive(carol)
    #expect(try await true == group.isArchived(carol))

    try await group.unarchive(carol)
    #expect(try await false == group.isArchived(carol))
    #expect(try await "Popa" == group.remove(carol).lastName)
    #expect(try await nil == group.isArchived(carol))

    let lunch = try await group.add(flat.expense("Lunch", paidBy: flat.bob, sharedBy: [flat.ana, flat.bob]))
    var lateLunch = try #require(try await group.expense(withID: lunch))

    lateLunch.name = "Late lunch"
    #expect(try await "Lunch" == group.replace(lateLunch).name)
    #expect(try await "Late lunch" == group.remove(lunch).name)

    let payment = try await group.add(Transfer(sender: flat.ana, receiver: flat.bob, cost: .local(flat.euros(500)), date: flat.day))
    var larger = try #require(try await group.transfer(withID: payment))

    larger.cost = .local(flat.euros(700))
    #expect(try await group.replace(larger).cost == .local(flat.euros(500)))
    #expect(try await group.remove(payment).cost == .local(flat.euros(700)))

    try await group.rename(to: "Home")
    try await group.changeNote(to: "Bills")
    try await group.changeLanguage(to: .init("ro"))
    #expect("Home" == group.name)
    #expect("Bills" == group.note)
    #expect("ro" == group.language?.description)

    try await group.changeNote(to: nil)
    #expect(nil == group.note)

    try await group.changeNote(to: " Rent\n")
    #expect("Rent" == group.note)

    try await group.changeNote(to: " ")
    #expect(nil == group.note)

    let lei: CurrencyCode = try .init(code: "RON")
    try await group.changeCurrency(to: lei, rates: [flat.euro: .init(parsing: "5")])
    #expect(try await group.currency() == lei)
}

/// A new group that dropped what it starts with, its identifier included, kept a blank
/// note, or started under an identifier the rules refuse, or a saved one that loaded from
/// text that is not the saved form, would start an app from another group than the user made.
@Test
private func aGroupStartsWithWhatItIsGivenAndLoadsOnlyItsSavedForm() async throws {
    let euro: CurrencyCode = try .init(code: "EUR")
    let plain: ExpenseGroup = try .init(name: "Trip", currency: euro)

    #expect(try await nil == plain.note())
    #expect(try await nil == plain.language())

    let blank: ExpenseGroup = try .init(name: "Trip", currency: euro, note: " ")
    #expect(try await nil == blank.note())

    let named: ExpenseGroup = try .init(id: .init("flat-12"), name: "Flat", currency: euro)
    #expect(try await "flat-12" == named.id().rawValue)
    #expect(try await plain.id() != named.id())
    #expect(throws: EranosError.id(.controlCharacter, detail: "an identifier cannot contain control characters")) {
        try ExpenseGroup(id: .init(rawValue: "flat\n12"), name: "Flat", currency: euro)
    }
    #expect(throws: EranosError.expenseGroup(.emptyName, detail: "the group name must not be empty")) {
        try ExpenseGroup(name: " ", currency: euro)
    }
    #expect(throws: EranosError.invalidJSON(line: 1, column: 1, detail: "the saved group ends early, at line 1, column 1")) {
        try ExpenseGroup.load("{")
    }
    await #expect(throws: EranosError.self) {
        try await ExpenseGroup.load("{")
    }
}

/// A read handle that answered another way than the group, or read a member the group does not
/// hold as archived or active, would show a report of a group that is not there; one that kept
/// reading after its release, or kept the lock, would show a report of a group that may have
/// changed since.
@Test
private func aReadHandleReadsAsTheGroupDoesUntilItIsReleased() throws {
    let flat: Flat = try .init()
    let group = flat.group

    try group.archive(flat.bob)

    let snapshot: Snapshot = try .init(of: flat)
    let reader = try group.read()

    #expect(try reader.id() == snapshot.id)
    #expect(try reader.categories() == snapshot.categories)
    #expect(try reader.category(withID: flat.food) == snapshot.categories.last)
    #expect(try reader.currency() == flat.euro)
    #expect(try reader.expenses() == snapshot.expenses)
    #expect(try reader.expense(withID: flat.dinner) == snapshot.expenses.first)
    #expect(try reader.shares(of: flat.dinner) == snapshot.shares)
    #expect(try reader.summary() == snapshot.summary)
    #expect(try reader.members() == snapshot.members)
    #expect(try reader.member(withID: flat.ana) == snapshot.members.first)
    #expect(try false == reader.isArchived(flat.ana))
    #expect(try true == reader.isArchived(flat.bob))
    #expect(try nil == reader.isArchived(.init(rawValue: "nobody")))
    #expect(try "Flat" == reader.name())
    #expect(try "Rent" == reader.note())
    #expect(try "pt-PT" == reader.language()?.description)
    #expect(try reader.settlement(by: .greedy) == snapshot.settlement)
    #expect(try reader.transfers() == snapshot.transfers)
    #expect(try reader.transfer(withID: flat.repayment) == snapshot.transfers.first)
    #expect(try reader.amount(of: flat.repayment) == flat.euros(1_000))
    #expect(try reader.save() == snapshot.json)

    reader.release()
    reader.release()
    #expect(throws: EranosError.released(detail: "the handle was released")) {
        try reader.name()
    }

    try group.rename(to: "Home")
    #expect(try "Home" == group.withRead { reader throws(EranosError) in try reader.name() })
}

/// An asynchronous read handle that answered another way than the synchronous one, or held the
/// lock after its closure returned, would stop every later change.
@Test
private func anAsynchronousReadHandleReleasesTheLockWhenItsClosureReturns() async throws {
    let flat: Flat = try .init()
    let group = flat.group
    let reader = try await group.read()

    #expect(try "Flat" == reader.name())

    reader.release()

    let name = try await group.withRead { reader async throws(EranosError) in try reader.name() }
    #expect("Flat" == name)

    try await group.rename(to: "Home")
    #expect("Home" == group.name)
}

/// A write handle that answered another way than the group, let another call in, or kept running
/// after it was released would show an app a report and a change of two states of one group.
@Test
private func aWriteHandleReadsAndChangesTheGroupUntilItIsReleased() throws {
    let flat: Flat = try .init()
    let group = flat.group

    try group.archive(flat.bob)

    let snapshot: Snapshot = try .init(of: flat)
    let writer = try group.write()

    #expect(try writer.id() == snapshot.id)
    #expect(try writer.categories() == snapshot.categories)
    #expect(try writer.category(withID: flat.food) == snapshot.categories.last)
    #expect(try writer.currency() == flat.euro)
    #expect(try writer.expenses() == snapshot.expenses)
    #expect(try writer.expense(withID: flat.dinner) == snapshot.expenses.first)
    #expect(try writer.shares(of: flat.dinner) == snapshot.shares)
    #expect(try writer.summary() == snapshot.summary)
    #expect(try writer.members() == snapshot.members)
    #expect(try writer.member(withID: flat.ana) == snapshot.members.first)
    #expect(try false == writer.isArchived(flat.ana))
    #expect(try true == writer.isArchived(flat.bob))
    #expect(try "Flat" == writer.name())
    #expect(try "Rent" == writer.note())
    #expect(try "pt-PT" == writer.language()?.description)
    #expect(try writer.settlement(by: .greedy) == snapshot.settlement)
    #expect(try writer.transfers() == snapshot.transfers)
    #expect(try writer.transfer(withID: flat.repayment) == snapshot.transfers.first)
    #expect(try writer.amount(of: flat.repayment) == flat.euros(1_000))
    #expect(try writer.save() == snapshot.json)

    try writer.unarchive(flat.bob)
    try writer.rename(to: "Home")
    try writer.changeNote(to: nil)
    try writer.changeLanguage(to: nil)
    #expect(try "Home" == writer.name())
    #expect(try nil == writer.note())
    #expect(try nil == writer.language())

    let food = try #require(try writer.category(withID: flat.food))
    #expect(try writer.replace(food) == food)

    let dinner = try #require(try writer.expense(withID: flat.dinner))
    #expect(try writer.replace(dinner) == dinner)
    #expect(try writer.remove(flat.dinner) == dinner)
    #expect(try writer.add(dinner) == flat.dinner)

    let repayment = try #require(try writer.transfer(withID: flat.repayment))
    #expect(try writer.replace(repayment) == repayment)
    #expect(try writer.remove(flat.repayment) == repayment)
    #expect(try writer.add(repayment) == flat.repayment)

    let carol = try writer.add(Member(firstName: "Carol"))
    let popa = try #require(try writer.member(withID: carol))

    #expect(try writer.replace(popa) == popa)

    try writer.archive(carol)
    #expect(try true == writer.isArchived(carol))

    try writer.unarchive(carol)
    #expect(try writer.remove(carol) == popa)
    #expect(try writer.remove(flat.food) == food)
    #expect(try writer.add(food) == flat.food)

    let lei: CurrencyCode = try .init(code: "RON")
    try writer.changeCurrency(to: lei, rates: [flat.euro: .init(parsing: "5")])
    #expect(try writer.currency() == lei)

    writer.release()
    writer.release()
    #expect(throws: EranosError.released(detail: "the handle was released")) {
        try writer.name()
    }
    #expect(throws: EranosError.released(detail: "the handle was released")) {
        try writer.rename(to: "Flat")
    }
    #expect("Home" == group.name)

    try group.withWrite { writer throws(EranosError) in try writer.rename(to: "Flat") }
    #expect("Flat" == group.name)
}

/// An asynchronous write handle that answered another way than the synchronous one, or held the
/// lock after its closure returned, would stop every later call.
@Test
private func anAsynchronousWriteHandleReleasesTheLockWhenItsClosureReturns() async throws {
    let flat: Flat = try .init()
    let group = flat.group
    let writer = try await group.write()

    try writer.rename(to: "Home")
    #expect(try "Home" == writer.name())

    writer.release()

    let name = try await group.withWrite { writer async throws(EranosError) in try writer.name() }
    #expect("Home" == name)

    try await group.rename(to: "Flat")
    #expect("Flat" == group.name)
}

/// A handle's closure that throws the app's own error, or one Swift infers as throwing any error,
/// that did not compile, or held the lock after it threw, would leave an app to wrap every error in
/// the library's.
@Test
private func aHandlesClosureMayThrowAnyError() async throws {
    struct Stop: Error {}

    let flat: Flat = try .init()
    let group = flat.group

    #expect(throws: Stop.self) {
        try group.withRead { _ -> Int in throw Stop() }
    }
    #expect(throws: Stop.self) {
        try group.withWrite { _ -> Int in throw Stop() }
    }
    await #expect(throws: Stop.self) {
        try await group.withRead { _ async throws -> Int in throw Stop() }
    }
    await #expect(throws: Stop.self) {
        try await group.withWrite { _ async throws -> Int in throw Stop() }
    }
    #expect(try "Flat" == group.withRead { reader in try reader.name() })
    #expect(try 1 == group.withRead { _ in 1 })
    #expect(try "Flat" == group.withWrite { writer in try writer.name() })
    #expect(try await "Flat" == group.withRead { reader async throws in try reader.name() })
    #expect(try await "Flat" == group.withWrite { writer async throws in try writer.name() })

    try await group.rename(to: "Home")
    #expect("Home" == group.name)
}

/// A cancelled task whose call still ran would change the group after the app gave the change
/// up; one whose call was never cancelled would keep waiting for a lock it no longer needs.
@Test
private func cancellingATaskCancelsItsCallAndLeavesTheGroupAsItWas() async throws {
    let flat: Flat = try .init()
    let group = flat.group
    let (gate, opener) = AsyncStream<Void>.makeStream()
    let task = Task {
        // Waits until the task is cancelled, so that the call starts cancelled.
        for await _ in gate {}

        return try await group.add(Member(firstName: "Carol"))
    }

    task.cancel()
    opener.finish()

    let result = await task.result
    #expect(throws: EranosError.cancelled(detail: "the call was cancelled")) {
        try result.get()
    }
    #expect(try await 2 == group.members().count)
}

/// A failure the library does not describe, such as a defect in the bindings, that escaped the
/// typed error would crash an app that catches only it.
@Test
private func aFailureTheLibraryDoesNotDescribeIsUnexpected() async {
    #expect(throws: EranosError.unexpected(detail: "Unexpected()")) {
        try converting { () throws -> Int in throw Unexpected() }
    }
    await #expect(throws: EranosError.unexpected(detail: "Unexpected()")) {
        try await converting { _ async throws -> Int in throw Unexpected() }
    }
}

/// A failure that is not the library's.
private struct Unexpected: Error {}
