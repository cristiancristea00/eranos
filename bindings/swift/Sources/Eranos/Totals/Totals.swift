internal import EranosGenerated

/// The group's totals: overall, per member, per category, and per member per category, all in the
/// group currency.
public struct Summary: Hashable, Sendable {
    /// What the group spent.
    public let totalSpent: Money

    /// The totals of every member.
    public let members: [MemberSummary]

    /// The total of every category.
    public let categoryTotals: [CategoryTotal]

    /// The totals per category of every member.
    public let memberCategoryTotals: [MemberCategoryTotals]

    internal init(_ summary: EranosGenerated.Summary) {
        self.totalSpent = .init(summary.totalSpent)
        self.members = summary.members.map(MemberSummary.init)
        self.categoryTotals = summary.categoryTotals.map(CategoryTotal.init)
        self.memberCategoryTotals = summary.memberCategoryTotals.map(MemberCategoryTotals.init)
    }

    /// The totals of the member with the identifier `id`: all zero, and settled, for a member
    /// without entries.
    public func member(withID id: Member.ID) -> MemberSummary {
        self.members.first { totals in totals.member == id } ?? .init(zeroFor: id, in: self.totalSpent.currency)
    }

    /// The spending in the category with the identifier `id`: zero for a category without
    /// expenses.
    public func categoryTotal(of id: Category.ID) -> Money {
        self.categoryTotals.first { total in total.category == id }?.total ?? .zero(in: self.totalSpent.currency)
    }

    /// The share of the member with the identifier `member` of the spending in the category with the
    /// identifier `category`: zero when they have none there.
    public func memberCategoryTotal(of member: Member.ID, in category: Category.ID) -> Money {
        let totals = self.memberCategoryTotals.first { totals in totals.member == member }?.totals ?? []

        return totals.first { total in total.category == category }?.total ?? .zero(in: self.totalSpent.currency)
    }
}

/// A member's totals, in the group currency.
public struct MemberSummary: Hashable, Sendable {
    /// The member.
    public let member: Member.ID

    /// What the member paid for expenses.
    public let paid: Money

    /// The member's share of the expenses: what they consumed.
    public let share: Money

    /// What the member sent in transfers.
    public let sent: Money

    /// What the member received in transfers.
    public let received: Money

    /// What the member is owed, less what they owe: positive when they get money back.
    public let net: Money

    /// Where the member stands.
    public let balance: Balance

    fileprivate init(_ summary: EranosGenerated.MemberSummary) {
        self.member = .init(rawValue: summary.member)
        self.paid = .init(summary.paid)
        self.share = .init(summary.share)
        self.sent = .init(summary.sent)
        self.received = .init(summary.received)
        self.net = .init(summary.net)
        self.balance = .init(summary.balance)
    }

    fileprivate init(zeroFor member: Member.ID, in currency: CurrencyCode) {
        let zero: Money = .zero(in: currency)
        self.member = member
        self.paid = zero
        self.share = zero
        self.sent = zero
        self.received = zero
        self.net = zero
        self.balance = .settled
    }
}

/// What the expenses of a category add up to, in the group currency.
public struct CategoryTotal: Hashable, Sendable {
    /// The category.
    public let category: Category.ID

    /// The total.
    public let total: Money

    fileprivate init(_ total: EranosGenerated.CategoryTotal) {
        self.category = .init(rawValue: total.category)
        self.total = .init(total.total)
    }
}

/// What one member's shares add up to in each category.
public struct MemberCategoryTotals: Hashable, Sendable {
    /// The member.
    public let member: Member.ID

    /// The member's total in every category they have a share in.
    public let totals: [CategoryTotal]

    fileprivate init(_ totals: EranosGenerated.MemberCategoryTotals) {
        self.member = .init(rawValue: totals.member)
        self.totals = totals.totals.map(CategoryTotal.init)
    }
}

/// Where a member stands with the group.
public enum Balance: Hashable, Sendable, CustomStringConvertible {
    /// The member owes the others the amount.
    case owes(Money)

    /// The member owes nothing and is owed nothing.
    case settled

    /// The others owe the member the amount.
    case getsBack(Money)

    /// The balance as the library writes it: "owes 12.00 EUR".
    public var description: String {
        EranosGenerated.balanceFormat(balance: self.generated)
    }

    private var generated: EranosGenerated.Balance {
        switch self {
        case let .owes(amount):
            .owes(amount: amount.generated)
        case .settled:
            .settled
        case let .getsBack(amount):
            .getsBack(amount: amount.generated)
        }
    }

    fileprivate init(_ balance: EranosGenerated.Balance) {
        switch balance {
        case let .owes(amount):
            self = .owes(.init(amount))
        case .settled:
            self = .settled
        case let .getsBack(amount):
            self = .getsBack(.init(amount))
        }
    }
}

/// How one expense divides, in the group currency.
public struct ExpenseShares: Hashable, Sendable {
    /// What every member paid and consumed.
    public let members: [MemberShare]

    /// The total: the amount and the tip.
    public let total: Money

    /// The tip.
    public let tip: Money

    internal init(_ shares: EranosGenerated.ExpenseShares) {
        self.members = shares.members.map(MemberShare.init)
        self.total = .init(shares.total)
        self.tip = .init(shares.tip)
    }
}

/// What one member paid of an expense and what their share of it is.
public struct MemberShare: Hashable, Sendable {
    /// The member.
    public let member: Member.ID

    /// What the member paid, tip included.
    public let paid: Money

    /// The member's share, tip included.
    public let share: Money

    fileprivate init(_ share: EranosGenerated.MemberShare) {
        self.member = .init(rawValue: share.member)
        self.paid = .init(share.paid)
        self.share = .init(share.share)
    }
}

/// The payments that settle every balance.
public struct SettlementPlan: Hashable, Sendable {
    /// The payments, ordered by payer and then by recipient.
    public let payments: [Payment]

    /// The strategy that produced them: the one asked for, or, for the adaptive strategy, the one
    /// whose plan it chose.
    public let strategy: SettlementStrategy

    internal init(_ settlement: EranosGenerated.SettlementPlan) {
        self.payments = settlement.payments.map(Payment.init)
        self.strategy = .init(settlement.strategy)
    }
}

/// One payment of a settlement: one member pays another an amount.
public struct Payment: Hashable, Sendable {
    /// The member who pays.
    public let sender: Member.ID

    /// The member who is paid.
    public let receiver: Member.ID

    /// The amount, in the group currency.
    public let amount: Money

    fileprivate init(_ payment: EranosGenerated.Payment) {
        self.sender = .init(rawValue: payment.sender)
        self.receiver = .init(rawValue: payment.receiver)
        self.amount = .init(payment.amount)
    }
}

/// How balances turn into payments.
public enum SettlementStrategy: Hashable, Sendable, CaseIterable {
    /// The fewest payments while at most 20 balances are left after exact opposites pay each other,
    /// the greedy plan beyond; the settlement's ``SettlementPlan/strategy`` names the strategy whose plan
    /// it is.
    case adaptive

    /// The fewest payments possible.
    case minimumTransfers

    /// The largest debtor pays the largest creditor, repeatedly, after exact opposites pay each other where that saves a payment.
    case greedy

    /// Everyone pays back the people who paid for them.
    case direct

    internal var generated: EranosGenerated.SettlementStrategy {
        switch self {
        case .adaptive:
            .adaptive
        case .minimumTransfers:
            .minimumTransfers
        case .greedy:
            .greedy
        case .direct:
            .direct
        }
    }

    internal init(_ strategy: EranosGenerated.SettlementStrategy) {
        switch strategy {
        case .adaptive:
            self = .adaptive
        case .minimumTransfers:
            self = .minimumTransfers
        case .greedy:
            self = .greedy
        case .direct:
            self = .direct
        }
    }
}
