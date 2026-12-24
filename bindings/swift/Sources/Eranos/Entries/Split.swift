internal import EranosGenerated

/// How an amount divides among members: equally, by parts, by percentages, or by exact amounts.
///
/// The library divides every amount so that the shares add up to it exactly, and gives any
/// minor unit left over by the rounding to a member it picks from the expense's identifier.
public enum Split: Hashable, Sendable, Codable {
    /// Every member pays the same.
    case equal([Member.ID])

    /// Every member pays in proportion to their parts.
    case parts([MemberParts])

    /// Every member pays a percentage; the percentages add up to 100 %.
    case percentages([MemberPercentage])

    /// Every member pays an exact amount; the amounts add up to what they divide.
    case amounts([MemberAmount])

    /// The members the split divides among, in the order it lists them.
    public var members: [Member.ID] {
        switch self {
        case let .equal(members):
            members
        case let .parts(shares):
            shares.map(\.member)
        case let .percentages(shares):
            shares.map(\.member)
        case let .amounts(shares):
            shares.map(\.member)
        }
    }

    internal var generated: EranosGenerated.Split {
        switch self {
        case let .equal(members):
            .equal(members: members.map(\.rawValue))
        case let .parts(shares):
            .parts(shares: shares.map(\.generated))
        case let .percentages(shares):
            .percentages(shares: shares.map(\.generated))
        case let .amounts(shares):
            .amounts(shares: shares.map(\.generated))
        }
    }

    internal init(_ split: EranosGenerated.Split) {
        switch split {
        case let .equal(members):
            self = .equal(members.map { .init(rawValue: $0) })
        case let .parts(shares):
            self = .parts(shares.map(MemberParts.init))
        case let .percentages(shares):
            self = .percentages(shares.map(MemberPercentage.init))
        case let .amounts(shares):
            self = .amounts(shares.map(MemberAmount.init))
        }
    }
}

/// The exact amount one member pays of a split.
public struct MemberAmount: Hashable, Sendable, Codable {
    /// The member.
    public var member: Member.ID

    /// The amount.
    public var amount: Money

    fileprivate var generated: EranosGenerated.MemberAmount {
        .init(member: self.member.rawValue, amount: self.amount.generated)
    }

    /// The share of `member`, who pays `amount`.
    public init(member: Member.ID, amount: Money) {
        self.member = member
        self.amount = amount
    }

    fileprivate init(_ share: EranosGenerated.MemberAmount) {
        self.init(member: .init(rawValue: share.member), amount: .init(share.amount))
    }
}

/// The parts one member pays in proportion to.
public struct MemberParts: Hashable, Sendable, Codable {
    /// The member.
    public var member: Member.ID

    /// The member's parts.
    public var parts: Parts

    fileprivate var generated: EranosGenerated.MemberParts {
        .init(member: self.member.rawValue, hundredths: self.parts.generated)
    }

    /// The share of `member`, who pays in proportion to `parts`.
    public init(member: Member.ID, parts: Parts) {
        self.member = member
        self.parts = parts
    }

    fileprivate init(_ share: EranosGenerated.MemberParts) {
        self.init(member: .init(rawValue: share.member), parts: .init(known: share.hundredths))
    }
}

/// The percentage one member pays.
public struct MemberPercentage: Hashable, Sendable, Codable {
    /// The member.
    public var member: Member.ID

    /// The member's percentage.
    public var percentage: Percentage

    fileprivate var generated: EranosGenerated.MemberPercentage {
        .init(member: self.member.rawValue, basisPoints: self.percentage.generated)
    }

    /// The share of `member`, who pays `percentage`.
    public init(member: Member.ID, percentage: Percentage) {
        self.member = member
        self.percentage = percentage
    }

    fileprivate init(_ share: EranosGenerated.MemberPercentage) {
        self.init(member: .init(rawValue: share.member), percentage: .init(known: share.basisPoints))
    }
}
