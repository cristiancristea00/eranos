// A group the tests share the shape of: two members, a category, an expense, and a transfer.

@testable internal import Eranos

/// A group of two with a category, an expense, and a transfer, and the identifiers the library
/// generated for them.
internal struct Flat {
    internal let ana: Member.ID
    internal let bob: Member.ID
    internal let day: CalendarDate
    internal let dinner: Expense.ID
    internal let euro: CurrencyCode
    internal let food: Category.ID
    internal let group: ExpenseGroup
    internal let repayment: Transfer.ID

    internal init() throws {
        self.euro = try .init(code: "EUR")
        self.day = try .init(year: 2026, month: 9, day: 23)
        self.group = try .init(name: "Flat", currency: self.euro, note: "Rent", language: .init("pt-pt"))
        self.ana = try self.group.add(Member(firstName: "Ana"))
        self.bob = try self.group.add(Member(firstName: "Bob"))
        self.food = try self.group.add(Category(name: "Food"))
        self.dinner = try self.group.add(
            Expense(
                name: "Dinner",
                cost: .local(.init(minorUnits: 3_000, currency: self.euro)),
                payers: .equal([self.ana]),
                split: .whole(.equal([self.ana, self.bob])),
                date: self.day,
                category: self.food
            )
        )
        self.repayment = try self.group.add(Transfer(sender: self.bob, receiver: self.ana, cost: .local(.init(minorUnits: 1_000, currency: self.euro)), date: self.day))
    }

    /// `minorUnits` cents.
    internal func euros(_ minorUnits: Int64) -> Money {
        .init(minorUnits: minorUnits, currency: self.euro)
    }

    /// An expense of 30.00 EUR that `payer` paid and `members` share equally.
    internal func expense(_ name: String, paidBy payer: Member.ID, sharedBy members: [Member.ID]) -> Expense {
        .init(name: name, cost: .local(self.euros(3_000)), payers: .equal([payer]), split: .whole(.equal(members)), date: self.day)
    }
}
