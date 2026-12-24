// The value types. Every text they show comes from the library, and every value an app builds
// is checked by the library's rules: a type that formatted on its own or let a refused value
// through would show an app another value than the library holds.

@testable private import Eranos
private import Testing

/// A currency, an amount, or a check that read or wrote another way than the library's would
/// show an app another amount than the group holds.
@Test
private func currenciesAndAmountsReadAndWriteAsTheLibraryDoes() throws {
    let euro: CurrencyCode = try .init(code: "EUR")
    #expect("EUR" == euro.code)
    #expect("Euro" == euro.name)
    #expect(978 == euro.numericCode)
    #expect(2 == euro.decimalPlaces)
    #expect("EUR" == euro.description)
    #expect(CurrencyCode.all.contains(euro))
    #expect(throws: EranosError.money(.unknownCurrency, detail: "unknown currency code")) {
        try CurrencyCode(code: "XYZ")
    }

    let price: Money = try .init(parsing: "12.5", in: euro)
    #expect(price == .init(minorUnits: 1_250, currency: euro))
    #expect("12.50 EUR" == price.description)
    #expect(try price.adding(.init(minorUnits: 50, currency: euro)) == .init(minorUnits: 1_300, currency: euro))
    #expect(try price.subtracting(.init(minorUnits: 50, currency: euro)) == .init(minorUnits: 1_200, currency: euro))

    let zero: Money = .zero(in: euro)
    #expect(zero == .init(minorUnits: 0, currency: euro))
    #expect([true, false, false] == [zero.isZero, zero.isPositive, zero.isNegative])
    #expect([false, true, false] == [price.isZero, price.isPositive, price.isNegative])

    let refund = try zero.subtracting(price)
    #expect([false, false, true] == [refund.isZero, refund.isPositive, refund.isNegative])

    let lei: CurrencyCode = try .init(code: "RON")
    #expect {
        try price.adding(.init(minorUnits: 1, currency: lei))
    } throws: { error in
        guard case .money(.currencyMismatch(left: euro, right: lei), _) = error as? EranosError else {
            return false
        }

        return true
    }
    #expect(throws: EranosError.self) {
        try Money(minorUnits: .max, currency: euro).adding(.init(minorUnits: 1, currency: euro))
    }
    #expect(throws: EranosError.self) {
        try Money(parsing: "twelve", in: euro)
    }
}

/// An amount or a balance written with other decimal places than its currency has would show
/// an app another amount than the group holds.
@Test
private func amountsAndBalancesWriteTheDecimalPlacesOfTheirCurrency() throws {
    let yen: Money = try .init(minorUnits: 12_345, currency: .init(code: "JPY"))
    #expect("12345 JPY" == yen.description)
    #expect("owes 12345 JPY" == Balance.owes(yen).description)
    #expect("gets back 12345 JPY" == Balance.getsBack(yen).description)
}

/// A rate, a percentage, or a number of parts read or written another way than the library's
/// would divide an expense another way than the group does.
@Test
private func ratesPercentagesAndPartsReadAndWriteAsTheLibraryDoes() throws {
    let rate: ExchangeRate = try .init(parsing: "4.970")
    #expect("4.97" == rate.description)
    #expect(rate == .init(known: "4.97"))

    let lei: CurrencyCode = try .init(code: "RON")
    let euro: CurrencyCode = try .init(code: "EUR")

    #expect(try ExchangeRate(parsing: "0.25").convert(.init(minorUnits: 2, currency: lei), into: euro) == .init(minorUnits: 1, currency: euro))
    #expect(throws: EranosError.self) {
        try ExchangeRate(parsing: "0")
    }
    #expect(throws: EranosError.self) {
        try ExchangeRate(parsing: "2").convert(.init(minorUnits: .max, currency: lei), into: euro)
    }

    let percentage: Percentage = try .init(parsing: "12.5 %")
    #expect(1_250 == percentage.basisPoints)
    #expect("12.5%" == percentage.description)
    #expect(try .init(basisPoints: 1_250) == percentage)
    #expect(throws: EranosError.money(.invalidPercentage, detail: "invalid percentage: expected a number with at most 2 decimal places")) {
        try Percentage(basisPoints: -1)
    }
    #expect(throws: EranosError.self) {
        try Percentage(parsing: "half")
    }

    let parts: Parts = try .init(parsing: "0.5")
    #expect(50 == parts.hundredths)
    #expect("0.5" == parts.description)
    #expect(try .init(hundredths: 50) == parts)
    #expect(throws: EranosError.money(.invalidParts, detail: "invalid parts: expected a positive number with at most 2 decimal places")) {
        try Parts(hundredths: 0)
    }
    #expect(throws: EranosError.self) {
        try Parts(parsing: "half")
    }
}

/// An app that holds amounts as doubles would get other cents in Swift than the library rounds
/// to, or an amount back from a number past the range.
@Test
private func amountsConvertFromDoublesAsTheLibraryConvertsThem() throws {
    let euro: CurrencyCode = try .init(code: "EUR")
    // The double nearest 1.005 lies just below it; its shortest form, 1.005, is what rounds.
    #expect(try Money(amount: 1.005, currency: euro) == .init(minorUnits: 101, currency: euro))
    #expect(throws: EranosError.money(.overflow, detail: "value out of range")) {
        try Money(amount: 1e21, currency: euro)
    }
}

/// A rate, a percentage, or parts held as a double would become other digits in Swift than in
/// the library, or a number too large for the layer's integers would wrap.
@Test
private func ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem() throws {
    #expect(try "0.30000000000000004" == ExchangeRate(0.1 + 0.2).description)
    #expect(throws: EranosError.money(.invalidExchangeRate, detail: "invalid exchange rate: expected a positive number with at most 18 decimal places")) {
        try ExchangeRate(0)
    }

    #expect(try 1_235 == Percentage(12.345).basisPoints)
    // Above 21 474 836.47 %, the basis points no longer fit an `Int32`.
    #expect(throws: EranosError.money(.invalidPercentage, detail: "invalid percentage: expected a number with at most 2 decimal places")) {
        try Percentage(30_000_000.0)
    }

    #expect(try 101 == Parts(1.005).hundredths)
    #expect(throws: EranosError.money(.invalidParts, detail: "invalid parts: expected a positive number with at most 2 decimal places")) {
        try Parts(30_000_000.0)
    }
}

/// The refusal of a number, text, or double that is not a quantity.
private let invalidQuantity: EranosError = .money(.invalidQuantity, detail: "invalid quantity: expected a positive number with at most 4 decimal places")

/// A quantity read or written another way than the library's, or one the library refuses let
/// through, would multiply a line of a bill into another total than the group holds.
@Test
private func quantitiesReadAndWriteAsTheLibraryDoes() throws {
    let weight: Quantity = try .init(parsing: "0.452")
    #expect(4_520 == weight.tenThousandths)
    #expect("0.452" == weight.description)
    #expect(try .init(tenThousandths: 4_520) == weight)

    let three: Quantity = try .init(whole: 3)
    #expect(30_000 == three.tenThousandths)
    #expect("3" == three.description)
    #expect(10_000 == Quantity.one.tenThousandths)
    #expect("1" == Quantity.one.description)
    #expect(try Quantity.one == .init(whole: 1))
    #expect(throws: invalidQuantity) {
        try Quantity(tenThousandths: 0)
    }
    // Above 922 337 203 685 477 whole units, the ten-thousandths no longer fit an `Int64`.
    #expect(throws: invalidQuantity) {
        try Quantity(whole: .max)
    }
    #expect(throws: invalidQuantity) {
        try Quantity(parsing: "half")
    }
}

/// A quantity held as a double would become other ten-thousandths in Swift than in the library,
/// or a number too large for an `Int64` of ten-thousandths would wrap.
@Test
private func quantitiesConvertFromDoublesAsTheLibraryConvertsThem() throws {
    #expect(try 4_521 == Quantity(0.45205).tenThousandths)
    #expect(throws: invalidQuantity) {
        try Quantity(1e15)
    }
}

/// A date or a time read or written another way than the library's, or one that does not exist,
/// would put an entry on another day.
@Test
private func datesAndTimesReadAndWriteAsTheLibraryDoes() throws {
    let date: CalendarDate = try .init(year: 2026, month: 9, day: 23)
    #expect("2026-09-23" == date.description)
    #expect(try .init(parsing: "2026-09-23") == date)
    #expect(2026 == date.year)
    #expect(9 == date.month)
    #expect(23 == date.day)
    #expect(throws: EranosError.calendar(.invalidDate, detail: "invalid date: expected an existing ISO 8601 date between years 1 and 9999")) {
        try CalendarDate(year: 2026, month: 2, day: 30)
    }
    #expect(throws: EranosError.self) {
        try CalendarDate(parsing: "2026-02-30")
    }

    let time: TimeOfDay = try .init(hour: 18, minute: 30)
    #expect("18:30" == time.description)
    #expect(try .init(parsing: "18:30") == time)
    #expect(18 == time.hour)
    #expect(30 == time.minute)
    #expect(throws: EranosError.calendar(.invalidTime, detail: "invalid time: expected an ISO 8601 time between 00:00 and 23:59 with zero seconds")) {
        try TimeOfDay(hour: 24, minute: 0)
    }
    #expect(throws: EranosError.self) {
        try TimeOfDay(parsing: "25:00")
    }
}

/// Contact and account details kept in another form than the library's, or refused ones let
/// through, would reach the group unchecked.
@Test
private func contactAndAccountDetailsReadAsTheLibraryDoes() throws {
    #expect(try "ana@example.com" == Email(" ana@example.com ").description)
    #expect(throws: EranosError.self) {
        try Email("ana")
    }

    let phone: PhoneNumber = try .init("+40 712 345 678")
    #expect("+40712345678" == phone.e164)
    #expect("+40 712 345 678" == phone.international)
    #expect("+40 712 345 678" == phone.description)
    #expect(throws: EranosError.self) {
        try PhoneNumber("0712345678")
    }

    let iban: IBAN = try .init("ro49 aaaa 1b31 0075 9384 0000")
    #expect("RO49AAAA1B31007593840000" == iban.description)
    #expect("RO" == iban.countryCode)
    #expect(throws: EranosError.paymentAccount(.invalidIBAN(.invalidChecksum), detail: "invalid IBAN: the check digits do not match")) {
        try IBAN("RO49AAAA1B31007593840001")
    }
    #expect(try "ana.pays" == Username(" ana.pays ").description)
    #expect(throws: EranosError.self) {
        try Username(" ")
    }
    #expect(try "pt-PT" == Language("pt-pt").description)
    #expect(throws: EranosError.language(.invalidLanguage, detail: "invalid language tag: expected a BCP 47 tag such as `en` or `ro-RO`")) {
        try Language("not a tag")
    }
}

/// Identifiers of different entities that compared, or printed, as each other's text would let
/// an app store one and read back another.
@Test
private func anIdentifierIsItsText() {
    let id: Member.ID = .init(rawValue: "0192f1c3-0000-7000-8000-000000000001")
    #expect("0192f1c3-0000-7000-8000-000000000001" == id.rawValue)
    #expect(id.description == id.rawValue)
    #expect(id == .init(rawValue: id.rawValue))
    #expect(id != .init(rawValue: "other"))
    #expect(id != .init(rawValue: "0192f1c3-0000-7000-8000-000000000002"))
    #expect(Member.ID(rawValue: "") == .init(rawValue: ""))
    #expect(id != .init(rawValue: ""))
}

/// A generated identifier that repeated an earlier one would put two entries under one identifier,
/// one that the library's check refused would give an entry an identifier the app cannot store and
/// check again, and one out of order would list entries out of their creation order.
@Test
private func generatedIdentifiersAreNewAcceptedAndInOrder() throws {
    let member: Member.ID = .generate()
    let expense: Expense.ID = .generate()

    #expect(member.rawValue != expense.rawValue)
    #expect(member.rawValue.utf8.lexicographicallyPrecedes(expense.rawValue.utf8))
    #expect(try member == .init(member.rawValue))
    #expect(try expense == .init(expense.rawValue))
}

/// Identifiers that compared or hashed as `String` does, which holds canonically equivalent texts
/// equal, would take two identifiers the library holds apart for one, and read or change the
/// other entry.
@Test
private func canonicallyEquivalentTextsStayTwoIdentifiers() throws {
    // "é" as one character, and as "e" and a combining acute accent.
    let composed = "\u{E9}"
    let decomposed = "e\u{301}"

    #expect(composed == decomposed)
    #expect(Member.ID(rawValue: composed) != .init(rawValue: decomposed))
    #expect(2 == Set([Member.ID(rawValue: composed), Member.ID(rawValue: decomposed)]).count)

    // A dot below and a dot above in both orders, which take as many bytes, so that the bytes
    // alone tell the texts apart.
    let belowFirst = "a\u{323}\u{307}"
    let aboveFirst = "a\u{307}\u{323}"

    #expect(belowFirst == aboveFirst)
    #expect(belowFirst.utf8.count == aboveFirst.utf8.count)
    #expect(Member.ID(rawValue: belowFirst) != .init(rawValue: aboveFirst))
    #expect(2 == Set([Member.ID(rawValue: belowFirst), Member.ID(rawValue: aboveFirst)]).count)

    let group = try Flat().group
    let first = try group.add(Member(id: .init(composed), firstName: "Elena"))
    let second = try group.add(Member(id: .init(decomposed), firstName: "Emil"))

    #expect(try "Elena" == group.member(withID: first)?.firstName)
    #expect(try "Emil" == group.member(withID: second)?.firstName)
}

/// Text that is not an identifier, with the failure and the message the library refuses it with.
private struct RefusedIdentifier {
    fileprivate let text: String
    fileprivate let failure: IDFailure
    fileprivate let message: String
}

/// A refusal that reached an app as another failure, or without the library's message, would
/// give its user another reason than the library's; refusing text the library accepts would put
/// an entry the group holds out of the app's reach; and a check that changed the text would give
/// an entry another identifier than the app's.
@Test
private func onlyTextThatCannotBeAnIdentifierIsRefused() throws {
    let group = try Flat().group
    // "â" is two bytes of UTF-8: 32 of them reach the limit of 64 bytes, and 33 pass it.
    let refusals: [RefusedIdentifier] = [
        .init(text: "", failure: .empty, message: "an identifier must not be empty"),
        .init(text: .init(repeating: "a", count: 65), failure: .tooLong, message: "an identifier can be at most 64 bytes long"),
        .init(text: .init(repeating: "â", count: 33), failure: .tooLong, message: "an identifier can be at most 64 bytes long"),
        .init(text: "a\tb", failure: .controlCharacter, message: "an identifier cannot contain control characters"),
        .init(text: " ana", failure: .surroundingWhitespace, message: "an identifier cannot start or end with whitespace")
    ]

    for refusal in refusals {
        #expect(throws: EranosError.id(refusal.failure, detail: refusal.message)) {
            try Member.ID(refusal.text)
        }
        #expect(throws: EranosError.id(refusal.failure, detail: refusal.message)) {
            try group.member(withID: .init(rawValue: refusal.text))
        }
    }

    // Kept as it is, case and inner spaces included.
    for text in ["nobody", "Ana Maria", "-food", "!a", "Lisboa · 2026", String(repeating: "a", count: 64), String(repeating: "â", count: 32)] {
        #expect(try text == Member.ID(text).rawValue)
        #expect(try nil == group.member(withID: .init(rawValue: text)))
    }
}
