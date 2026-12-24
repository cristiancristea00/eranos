// A weekend trip in a few lines: three friends, two shared expenses, the totals, and who pays whom. The port of the
// Rust example `quickstart`, which prints the same report.

private import Eranos
private import Report

private struct ExpenseRow: TableRow {
    fileprivate static let headers = ["Expense", "Paid by", "Shared by", "Amount"]

    fileprivate let name: String
    fileprivate let payers: String
    fileprivate let participants: String
    fileprivate let amount: Money

    fileprivate var cells: [String] {
        [self.name, self.payers, self.participants, "\(self.amount)"]
    }
}

private struct MemberRow: TableRow {
    fileprivate static let headers = ["Member", "Paid", "Consumed", "Balance"]

    fileprivate let name: String
    fileprivate let paid: Money
    fileprivate let consumed: Money
    fileprivate let balance: Balance

    fileprivate var cells: [String] {
        [self.name, "\(self.paid)", "\(self.consumed)", "\(self.balance)"]
    }
}

private struct PaymentRow: TableRow {
    fileprivate static let headers = ["From", "To", "Amount"]

    fileprivate let sender: String
    fileprivate let receiver: String
    fileprivate let amount: Money

    fileprivate var cells: [String] {
        [self.sender, self.receiver, "\(self.amount)"]
    }
}

private func main() throws(EranosError) {
    let euro: CurrencyCode = try .init(code: "EUR")
    let group: ExpenseGroup = try .init(name: "Weekend in Sinaia", currency: euro)

    title(group.name)
    print("""
        Three friends rent a cabin and buy groceries. The group keeps its books in \(group.currency), so
        every total, balance, and payment below is in \(group.currency).
        """)

    section("1. Members")
    let ana = try group.add(Member(firstName: "Ana"))
    let bob = try group.add(Member(firstName: "Bob"))
    let carol = try group.add(Member(firstName: "Carol"))

    print("\(group.members().count) people joined the group: \(try names(group, [ana, bob, carol])).")

    section("2. Expenses")
    print("""
        Each expense records who paid and who shares it. Here everyone shares everything
        equally.
        """)

    let friday: CalendarDate = try .init(year: 2026, month: 9, day: 25)
    let everyone: Split = .equal([ana, bob, carol])

    _ = try group.add(Expense(name: "Cabin", cost: .local(.init(parsing: "240.00", in: euro)), payers: .equal([ana]), split: .whole(everyone), date: friday))
    _ = try group.add(Expense(name: "Groceries", cost: .local(.init(parsing: "60.00", in: euro)), payers: .equal([bob]), split: .whole(everyone), date: friday))
    printTable(
        try group.expenses().map { expense throws(EranosError) in
            ExpenseRow(
                name: expense.name,
                payers: try names(group, expense.payers.members),
                participants: try names(group, try expense.split.participants()),
                amount: try expense.total()
            )
        },
        numbersFrom: 3
    )

    section("3. Who paid and who consumed")
    let summary = group.summary
    print("""
        The group spent \(summary.totalSpent) in total. A member's share of an expense is what they consumed,
        and their balance is what they paid minus what they consumed.
        """)
    printTable(
        group.members().map { member in
            let totals = summary.member(withID: member.id)

            return MemberRow(name: member.firstName, paid: totals.paid, consumed: totals.share, balance: totals.balance)
        },
        numbersFrom: 1
    )

    let anaTotals = summary.member(withID: ana)
    print("Ana paid \(anaTotals.paid) but consumed only \(anaTotals.share), so the others owe her the difference.")

    section("4. Settling up")
    let settlement = try group.settlement(by: .minimumTransfers)
    print("The fewest payments that bring every balance to zero (\(settlement.payments.count) in total):")
    printTable(
        try settlement.payments.map { payment throws(EranosError) in
            PaymentRow(sender: try names(group, [payment.sender]), receiver: try names(group, [payment.receiver]), amount: payment.amount)
        },
        numbersFrom: 2
    )
    print("Once these payments are made, nobody owes anything.")

    // Everyone's share is 100.00: Ana gets back 140.00 from Bob (40.00) and Carol (100.00).
    let spent: Money = try .init(parsing: "300.00", in: euro)
    let owed: Money = try .init(parsing: "140.00", in: euro)

    precondition(spent == summary.totalSpent)
    precondition(.getsBack(owed) == anaTotals.balance)
    precondition(2 == settlement.payments.count)
}

try main()
