internal import EranosGenerated

/// A person in the group: a first name, and optionally more ways to reach and pay them.
///
/// A member has an identifier from the moment they are made: the app's own, which
/// ``init(id:firstName:lastName:email:phone:accounts:)`` takes, or one that
/// ``init(firstName:lastName:email:phone:accounts:)`` generates.
public struct Member: Hashable, Sendable, Identifiable, Codable {
    // `ID` is the name Swift gives an identifier type, as `Identifiable.ID` does.
    /// The identifier of a member.
    public typealias ID = Identifier<Self> // swiftlint:disable:this type_name

    /// The identifier, which the app gives: its own, or one ``Identifier/generate()`` makes.
    public var id: ID

    /// The first name.
    public var firstName: String

    /// The last name.
    public var lastName: String?

    /// The email address.
    public var email: Email?

    /// The phone number.
    public var phone: PhoneNumber?

    /// Where the member can be paid, in the order they were given.
    public var accounts: [PaymentAccount]

    internal var generated: EranosGenerated.Member {
        .init(
            id: self.id.rawValue,
            firstName: self.firstName,
            lastName: self.lastName,
            email: self.email?.description,
            phone: self.phone?.generated,
            accounts: self.accounts.map(\.generated)
        )
    }

    /// A member called `firstName`, under `id`, which the app gives: its own, or one
    /// ``Identifier/generate()`` makes; ``init(firstName:lastName:email:phone:accounts:)``
    /// generates it.
    public init(
        id: ID,
        firstName: String,
        lastName: String? = nil,
        email: Email? = nil,
        phone: PhoneNumber? = nil,
        accounts: [PaymentAccount] = []
    ) {
        self.id = id
        self.firstName = firstName
        self.lastName = lastName
        self.email = email
        self.phone = phone
        self.accounts = accounts
    }

    /// A member called `firstName`, under an identifier ``Identifier/generate()`` makes when this
    /// is called; ``init(id:firstName:lastName:email:phone:accounts:)`` takes the app's own.
    public init(
        firstName: String,
        lastName: String? = nil,
        email: Email? = nil,
        phone: PhoneNumber? = nil,
        accounts: [PaymentAccount] = []
    ) {
        self.init(
            id: .generate(),
            firstName: firstName,
            lastName: lastName,
            email: email,
            phone: phone,
            accounts: accounts
        )
    }

    internal init(_ member: EranosGenerated.Member) {
        self.init(
            id: .init(rawValue: member.id),
            firstName: member.firstName,
            lastName: member.lastName,
            email: member.email.map { .init(known: $0) },
            phone: member.phone.map { .init($0) },
            accounts: member.accounts.map(PaymentAccount.init)
        )
    }
}

/// A place to send a member money, with a label: "Main account".
public struct PaymentAccount: Hashable, Sendable, Codable {
    /// The label.
    public var name: String

    /// The IBAN or the username.
    public var details: PaymentAccountDetails

    fileprivate var generated: EranosGenerated.PaymentAccount {
        .init(name: self.name, details: self.details.generated)
    }

    /// The account labelled `name`, at `details`.
    public init(name: String, details: PaymentAccountDetails) {
        self.name = name
        self.details = details
    }

    fileprivate init(_ account: EranosGenerated.PaymentAccount) {
        self.init(name: account.name, details: .init(account.details))
    }
}

/// Where a member can be paid: a bank account or a payment-app username.
public enum PaymentAccountDetails: Hashable, Sendable, Codable {
    /// A bank account.
    case iban(IBAN)

    /// A username in a payment app.
    case username(Username)

    internal var generated: EranosGenerated.PaymentAccountDetails {
        switch self {
        case let .iban(iban):
            .iban(iban: iban.description, countryCode: iban.countryCode)
        case let .username(username):
            .username(username: username.description)
        }
    }

    internal init(_ details: EranosGenerated.PaymentAccountDetails) {
        switch details {
        case let .iban(iban, countryCode):
            self = .iban(.init(EranosGenerated.Iban(iban: iban, countryCode: countryCode)))
        case let .username(username):
            self = .username(.init(known: username))
        }
    }
}
