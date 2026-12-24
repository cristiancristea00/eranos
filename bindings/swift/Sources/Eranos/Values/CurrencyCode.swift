internal import EranosGenerated

/// A currency with minor units, as ISO 4217 lists it: the only currencies an amount can be in.
///
/// A currency holds what the library's list, which the package reads once, says of it. Create one
/// from its code with ``init(code:)``, or pick one from ``all``; the library gives one with every
/// amount, as the group currency, and in a failure.
/// Currencies order by their codes, as the library orders them; a currency encodes as its code,
/// and decodes through ``init(code:)``.
public struct CurrencyCode: Hashable, Sendable, Comparable, Codable, CustomStringConvertible {
    /// Every currency with minor units, by code.
    public static let all: [Self] = EranosGenerated.currencies().map(Self.init(generated:))

    /// The currency of each numeric code, at the code's index, so that an amount finds its currency
    /// without a hash.
    private static let byNumericCode: [Self?] = {
        var table: [Self?] = .init(repeating: nil, count: 1_000)

        for currency in Self.all {
            table[currency.numericCode] = currency
        }

        return table
    }()

    /// The details as the library gives them.
    internal let generated: EranosGenerated.CurrencyDetails

    /// The three-letter code: "EUR".
    public var code: String {
        self.generated.code
    }

    /// The English name: "Euro".
    public var name: String {
        self.generated.name
    }

    /// The three-digit numeric code: 978 for the euro.
    public var numericCode: Int {
        .init(self.generated.numericCode)
    }

    /// How many decimal places its minor unit has: 2 for the euro, 0 for the yen.
    public var decimalPlaces: Int {
        .init(self.generated.decimalPlaces)
    }

    /// The code: "EUR".
    public var description: String {
        self.code
    }

    /// The currency with the ISO 4217 code `code`.
    ///
    /// - Throws: ``EranosError/money(_:detail:)`` with ``MoneyFailure/unknownCurrency`` for a code
    ///   that names no currency with minor units.
    public init(code: String) throws(EranosError) {
        let numericCode = try converting { try EranosGenerated.currencyParse(code: code) }
        self.init(numericCode)
    }

    private init(generated: EranosGenerated.CurrencyDetails) {
        self.generated = generated
    }

    /// The currency that crosses as `numericCode`, the numeric code of one of the library's
    /// currencies.
    internal init(_ numericCode: Int32) {
        guard let currency = Self.byNumericCode[Int(numericCode)] else {
            preconditionFailure("no currency has the numeric code \(numericCode)")
        }

        self = currency
    }

    /// The currency `decoder` holds as its code.
    ///
    /// - Throws: `DecodingError.dataCorrupted` with the library's refusal of a code that names no
    ///   currency with minor units.
    public init(from decoder: any Decoder) throws {
        let code = try decoder.singleValueContainer().decode(String.self)
        self = try decoded(decoder) { () throws(EranosError) in try .init(code: code) }
    }

    /// Writes the code to `encoder`.
    public func encode(to encoder: any Encoder) throws {
        var container = encoder.singleValueContainer()
        try container.encode(self.code)
    }

    /// Whether the code of `left` comes before the code of `right`.
    public static func < (left: Self, right: Self) -> Bool {
        left.code.utf8.lexicographicallyPrecedes(right.code.utf8)
    }
}
