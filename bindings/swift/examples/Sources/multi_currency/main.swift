// A trip across currencies: the group keeps its books in EUR, expenses and a cash repayment in RON and HUF carry a rate
// fixed when they are entered, and the group later moves its books to RON. The port of the Rust example `multi_currency`,
// which prints the same report.

private import Eranos
private import Report

private struct EntryRow: TableRow {
    fileprivate static let headers = ["Entry", "Paid by", "Entered as", "Rate", "In the group currency"]

    fileprivate let name: String
    fileprivate let payer: String
    fileprivate let original: Money
    fileprivate let rate: ExchangeRate
    fileprivate let converted: Money

    fileprivate var cells: [String] {
        [self.name, self.payer, "\(self.original)", "\(self.rate)", "\(self.converted)"]
    }
}

private struct BalanceRow: TableRow {
    fileprivate static let headers = ["Member", "Paid", "Consumed", "Sent", "Received", "Balance"]

    fileprivate let name: String
    fileprivate let paid: Money
    fileprivate let consumed: Money
    fileprivate let sent: Money
    fileprivate let received: Money
    fileprivate let balance: Balance

    fileprivate var cells: [String] {
        [self.name, "\(self.paid)", "\(self.consumed)", "\(self.sent)", "\(self.received)", "\(self.balance)"]
    }
}

private let euro: CurrencyCode = try .init(code: "EUR")
private let forint: CurrencyCode = try .init(code: "HUF")
private let leu: CurrencyCode = try .init(code: "RON")

/// The first name of `member` in `group`, or `?` for one the group does not hold.
private func name(_ group: ExpenseGroup, _ member: Member.ID) throws(EranosError) -> String {
    try names(group, [member])
}

/// Every expense and transfer, as entered and in the group currency.
private func printEntries(_ group: ExpenseGroup) throws(EranosError) {
    let zero: Money = .zero(in: group.currency)
    let expenses = try group.expenses().map { expense throws(EranosError) in
        EntryRow(
            name: expense.name,
            payer: try names(group, expense.payers.members),
            original: try expense.total(),
            rate: try rate(of: expense.cost),
            converted: try group.shares(of: expense.id)?.total ?? zero
        )
    }
    let transfers = try group.transfers().map { transfer throws(EranosError) in
        EntryRow(
            name: "Transfer to \(try name(group, transfer.receiver))",
            payer: try name(group, transfer.sender),
            original: transfer.cost.amount,
            rate: try rate(of: transfer.cost),
            converted: try group.amount(of: transfer.id) ?? zero
        )
    }

    printTable(expenses + transfers, numbersFrom: 2)
}

/// The rate `cost` was entered at: 1 for a cost in the group currency.
private func rate(of cost: Cost) throws(EranosError) -> ExchangeRate {
    switch cost {
    case .local:
        try .init(parsing: "1")
    case let .converted(_, rate):
        rate
    }
}

private func printBalances(_ group: ExpenseGroup) throws(EranosError) {
    let summary = group.summary
    printTable(
        group.members().map { member in
            let totals = summary.member(withID: member.id)

            return BalanceRow(
                name: member.firstName,
                paid: totals.paid,
                consumed: totals.share,
                sent: totals.sent,
                received: totals.received,
                balance: totals.balance
            )
        },
        numbersFrom: 1
    )
}

private func expenses(_ group: ExpenseGroup, _ ana: Member.ID, _ bob: Member.ID) throws(EranosError) {
    section("1. Expenses in three currencies")
    let both: Split = .equal([ana, bob])
    _ = try group.add(
        Expense(
            name: "Fuel",
            cost: .converted(try .init(parsing: "400.00", in: leu), rate: try .init(parsing: "0.2")),
            payers: .equal([ana]),
            split: .whole(both),
            date: try .init(year: 2026, month: 8, day: 1)
        )
    )
    _ = try group.add(
        Expense(
            name: "Dinner",
            cost: .converted(try .init(parsing: "24000.00", in: forint), rate: try .init(parsing: "0.0025")),
            payers: .equal([bob]),
            split: .whole(both),
            date: try .init(year: 2026, month: 8, day: 2)
        )
    )
    _ = try group.add(
        Expense(
            name: "Ferry",
            cost: .local(try .init(parsing: "60.00", in: euro)),
            payers: .equal([bob]),
            split: .whole(both),
            date: try .init(year: 2026, month: 8, day: 3)
        )
    )
    try printEntries(group)
    print("""
        The rate says how many \(group.currency) one unit of the entry's currency is worth: 400.00 RON at
        0.2 is 80.00 EUR. The ferry was paid in the group currency, a local cost at 1.
        """)
}

private func repayment(_ group: ExpenseGroup, _ ana: Member.ID, _ bob: Member.ID) throws(EranosError) {
    section("3. A repayment in cash, in another currency")
    _ = try group.add(
        Transfer(
            sender: ana,
            receiver: bob,
            cost: .converted(try .init(parsing: "100.00", in: leu), rate: try .init(parsing: "0.2")),
            date: try .init(year: 2026, month: 8, day: 4),
            note: "Cash at the border"
        )
    )
    print("""
        Ana pays Bob 100.00 RON in cash, which at 0.2 is exactly the 20.00 EUR she owed.
        Transfers move balances but are not spending, so the total stays at \(group.summary.totalSpent):
        """)
    try printBalances(group)
}

private func newCurrency(_ group: ExpenseGroup) throws(EranosError) {
    section("4. Moving the books to another currency")
    print("""
        Changing the group currency needs a rate into the new currency for every other
        currency in use: 1 EUR = 5 RON and 1 HUF = 0.0125 RON. Entries in those currencies
        take the new rate; entries already in RON become local costs, at 1.
        """)
    try group.changeCurrency(to: leu, rates: [euro: try .init(parsing: "5"), forint: try .init(parsing: "0.0125")])
    try printEntries(group)
    print("In \(group.currency), the trip cost \(group.summary.totalSpent), and everyone is still settled:")
    try printBalances(group)
}

private func main() throws(EranosError) {
    let group: ExpenseGroup = try .init(name: "Danube road trip", currency: euro)
    let ana = try group.add(Member(firstName: "Ana"))
    let bob = try group.add(Member(firstName: "Bob"))

    print("\(group.name): expenses in several currencies")
    print("════════════════════════════════════════════════")
    print("""
        Ana and Bob drive from Romania to Hungary. The group keeps its books in \(group.currency); an
        expense in another currency carries the exchange rate used when it was entered,
        and is converted once, rounding half away from zero to the cent.
        """)
    try expenses(group, ana, bob)

    section("2. Balances")
    print("""
        The group spent \(group.summary.totalSpent). Bob paid 120.00 of it but consumed half, so he gets back the
        difference:
        """)
    try printBalances(group)

    let owed: Money = try .init(parsing: "20.00", in: euro)
    let afterExpenses = group.summary

    precondition(.getsBack(owed) == afterExpenses.member(withID: bob).balance)

    try repayment(group, ana, bob)

    let afterRepayment = group.summary
    precondition(.settled == afterRepayment.member(withID: bob).balance)

    try newCurrency(group)

    // 400 RON of fuel, 300 of dinner, 300 of ferry; still settled.
    let spent: Money = try .init(parsing: "1000.00", in: leu)
    let afterChange = group.summary

    precondition(spent == afterChange.totalSpent)
    precondition(.settled == afterChange.member(withID: bob).balance)
}

try main()
