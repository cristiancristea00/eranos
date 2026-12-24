// The error every call throws. A failure converted to another module's case, to another
// failure, with another payload, or without the library's message would show an app
// another failure than the library's, so every failure the generated code can report is
// converted here, and every case's message is read back.

@testable private import Eranos
private import EranosGenerated
private import Testing

/// A failure of the generated code, beside the error it must become.
private struct Conversion {
    fileprivate let expected: Eranos.EranosError
    fileprivate let generated: EranosGenerated.EranosError
}

/// The currency `code` with a name, a numeric code, and decimal places of its own, as the
/// generated code holds it: the library lists no such currency, so a conversion that looked the
/// code up would change them.
private func generatedCurrency(_ code: String) -> EranosGenerated.CurrencyDetails {
    .init(code: code, name: "Test \(code)", numericCode: 999, decimalPlaces: 4)
}

/// The currency `generatedCurrency(code)`.
private func currency(_ code: String) -> Eranos.CurrencyCode {
    .init(generatedCurrency(code))
}

/// `minorUnits` minor units of the currency "EUR", as the generated code holds them.
private func generatedEuros(_ minorUnits: Int64) -> EranosGenerated.Money {
    .init(minorUnits: minorUnits, currency: generatedCurrency("EUR"))
}

/// `minorUnits` minor units of the currency "EUR".
private func euros(_ minorUnits: Int64) -> Eranos.Money {
    .init(minorUnits: minorUnits, currency: currency("EUR"))
}

/// The identifier written `text`, of the entity the call site expects.
private func id<Entity>(_ text: String) -> Identifier<Entity> {
    .init(rawValue: text)
}

/// Every failure the generated code can report, with every reason of a refused IBAN.
private let conversions: [Conversion] = [
    .init(
        expected: .id(.empty, detail: "detail"),
        generated: .Id(failure: .empty, detail: "detail")
    ),
    .init(
        expected: .id(.tooLong, detail: "detail"),
        generated: .Id(failure: .tooLong, detail: "detail")
    ),
    .init(
        expected: .id(.controlCharacter, detail: "detail"),
        generated: .Id(failure: .controlCharacter, detail: "detail")
    ),
    .init(
        expected: .id(.surroundingWhitespace, detail: "detail"),
        generated: .Id(failure: .surroundingWhitespace, detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.emptyName, detail: "detail"),
        generated: .PaymentAccount(failure: .emptyName, detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.invalidChecksum), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .invalidChecksum), detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.emptyUsername, detail: "detail"),
        generated: .PaymentAccount(failure: .emptyUsername, detail: "detail")
    ),
    .init(
        expected: .calendar(.invalidDate, detail: "detail"),
        generated: .Calendar(failure: .invalidDate, detail: "detail")
    ),
    .init(
        expected: .calendar(.invalidTime, detail: "detail"),
        generated: .Calendar(failure: .invalidTime, detail: "detail")
    ),
    .init(
        expected: .category(.emptyName, detail: "detail"),
        generated: .Category(failure: .emptyName, detail: "detail")
    ),
    .init(
        expected: .contact(.invalidEmail, detail: "detail"),
        generated: .Contact(failure: .invalidEmail, detail: "detail")
    ),
    .init(
        expected: .contact(.invalidPhoneNumber, detail: "detail"),
        generated: .Contact(failure: .invalidPhoneNumber, detail: "detail")
    ),
    .init(
        expected: .money(.invalidAmount, detail: "detail"),
        generated: .Money(failure: .invalidAmount, detail: "detail")
    ),
    .init(
        expected: .money(.tooManyDecimals(currency: currency("RON"), allowed: 29), detail: "detail"),
        generated: .Money(failure: .tooManyDecimals(currency: generatedCurrency("RON"), allowed: 29), detail: "detail")
    ),
    .init(
        expected: .money(.currencyMismatch(left: currency("RON"), right: currency("USD")), detail: "detail"),
        generated: .Money(failure: .currencyMismatch(left: generatedCurrency("RON"), right: generatedCurrency("USD")), detail: "detail")
    ),
    .init(
        expected: .money(.unknownCurrency, detail: "detail"),
        generated: .Money(failure: .unknownCurrency, detail: "detail")
    ),
    .init(
        expected: .money(.invalidExchangeRate, detail: "detail"),
        generated: .Money(failure: .invalidExchangeRate, detail: "detail")
    ),
    .init(
        expected: .money(.invalidParts, detail: "detail"),
        generated: .Money(failure: .invalidParts, detail: "detail")
    ),
    .init(
        expected: .money(.invalidPercentage, detail: "detail"),
        generated: .Money(failure: .invalidPercentage, detail: "detail")
    ),
    .init(
        expected: .money(.invalidQuantity, detail: "detail"),
        generated: .Money(failure: .invalidQuantity, detail: "detail")
    ),
    .init(
        expected: .money(.notFinite, detail: "detail"),
        generated: .Money(failure: .notFinite, detail: "detail")
    ),
    .init(
        expected: .money(.overflow, detail: "detail"),
        generated: .Money(failure: .overflow, detail: "detail")
    ),
    .init(
        expected: .member(.emptyFirstName, detail: "detail"),
        generated: .Member(failure: .emptyFirstName, detail: "detail")
    ),
    .init(
        expected: .expense(.emptyName, detail: "detail"),
        generated: .Expense(failure: .emptyName, detail: "detail")
    ),
    .init(
        expected: .expense(.nonPositiveAmount, detail: "detail"),
        generated: .Expense(failure: .nonPositiveAmount, detail: "detail")
    ),
    .init(
        expected: .expense(.currencyMismatch(expected: currency("USD"), found: currency("GBP")), detail: "detail"),
        generated: .Expense(failure: .currencyMismatch(expected: generatedCurrency("USD"), found: generatedCurrency("GBP")), detail: "detail")
    ),
    .init(
        expected: .expense(.emptySplit, detail: "detail"),
        generated: .Expense(failure: .emptySplit, detail: "detail")
    ),
    .init(
        expected: .expense(.duplicateMember(id("member-6")), detail: "detail"),
        generated: .Expense(failure: .duplicateMember(member: "member-6"), detail: "detail")
    ),
    .init(
        expected: .expense(.nonPositiveShare(id("member-9")), detail: "detail"),
        generated: .Expense(failure: .nonPositiveShare(member: "member-9"), detail: "detail")
    ),
    .init(
        expected: .expense(.amountsDoNotAddUp(expected: euros(3), actual: euros(2)), detail: "detail"),
        generated: .Expense(failure: .amountsDoNotAddUp(expected: generatedEuros(3), actual: generatedEuros(2)), detail: "detail")
    ),
    .init(
        expected: .expense(.percentagesDoNotAddUp(totalBasisPoints: 10), detail: "detail"),
        generated: .Expense(failure: .percentagesDoNotAddUp(totalBasisPoints: 10), detail: "detail")
    ),
    .init(
        expected: .expense(.noItems, detail: "detail"),
        generated: .Expense(failure: .noItems, detail: "detail")
    ),
    .init(
        expected: .expense(.emptyItemName, detail: "detail"),
        generated: .Expense(failure: .emptyItemName, detail: "detail")
    ),
    .init(
        expected: .expense(.itemsDoNotAddUp(expected: euros(8), actual: euros(7)), detail: "detail"),
        generated: .Expense(failure: .itemsDoNotAddUp(expected: generatedEuros(8), actual: generatedEuros(7)), detail: "detail")
    ),
    .init(
        expected: .expense(.negativeDiscount, detail: "detail"),
        generated: .Expense(failure: .negativeDiscount, detail: "detail")
    ),
    .init(
        expected: .expense(.discountAboveHundredPercent, detail: "detail"),
        generated: .Expense(failure: .discountAboveHundredPercent, detail: "detail")
    ),
    .init(
        expected: .expense(.discountAbovePrice, detail: "detail"),
        generated: .Expense(failure: .discountAbovePrice, detail: "detail")
    ),
    .init(
        expected: .expense(.negativeTip, detail: "detail"),
        generated: .Expense(failure: .negativeTip, detail: "detail")
    ),
    .init(
        expected: .expense(.overflow, detail: "detail"),
        generated: .Expense(failure: .overflow, detail: "detail")
    ),
    .init(
        expected: .settlement(.outOfMemory(balances: 31), detail: "detail"),
        generated: .Settlement(failure: .outOfMemory(balances: 31), detail: "detail")
    ),
    .init(
        expected: .transfer(.sameMember, detail: "detail"),
        generated: .Transfer(failure: .sameMember, detail: "detail")
    ),
    .init(
        expected: .transfer(.nonPositiveAmount, detail: "detail"),
        generated: .Transfer(failure: .nonPositiveAmount, detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.unsupportedFormat(format: 26), detail: "detail"),
        generated: .ExpenseGroup(failure: .unsupportedFormat(format: 26), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.emptyName, detail: "detail"),
        generated: .ExpenseGroup(failure: .emptyName, detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.missingExchangeRate(currency("RON")), detail: "detail"),
        generated: .ExpenseGroup(failure: .missingExchangeRate(currency: generatedCurrency("RON")), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.unexpectedExchangeRate, detail: "detail"),
        generated: .ExpenseGroup(failure: .unexpectedExchangeRate, detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.duplicateExchangeRate(currency("GBP")), detail: "detail"),
        generated: .ExpenseGroup(failure: .duplicateExchangeRate(currency: generatedCurrency("GBP")), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.duplicateMember(id("member-16")), detail: "detail"),
        generated: .ExpenseGroup(failure: .duplicateMember(member: "member-16"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.unknownMember(id("member-24")), detail: "detail"),
        generated: .ExpenseGroup(failure: .unknownMember(member: "member-24"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.archivedMember(id("member-11")), detail: "detail"),
        generated: .ExpenseGroup(failure: .archivedMember(member: "member-11"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.memberInUse(member: id("member-19"), expenses: [id("expenses-18")], transfers: [id("transfers-20")]), detail: "detail"),
        generated: .ExpenseGroup(failure: .memberInUse(member: "member-19", expenses: ["expenses-18"], transfers: ["transfers-20"]), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.duplicateCategory(id("category-12")), detail: "detail"),
        generated: .ExpenseGroup(failure: .duplicateCategory(category: "category-12"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.duplicateCategoryName(id("existing-13")), detail: "detail"),
        generated: .ExpenseGroup(failure: .duplicateCategoryName(existing: "existing-13"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.unknownCategory(id("category-22")), detail: "detail"),
        generated: .ExpenseGroup(failure: .unknownCategory(category: "category-22"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.builtInCategory, detail: "detail"),
        generated: .ExpenseGroup(failure: .builtInCategory, detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.duplicateExpense(id("expense-15")), detail: "detail"),
        generated: .ExpenseGroup(failure: .duplicateExpense(expense: "expense-15"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.unknownExpense(id("expense-23")), detail: "detail"),
        generated: .ExpenseGroup(failure: .unknownExpense(expense: "expense-23"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.duplicateTransfer(id("transfer-17")), detail: "detail"),
        generated: .ExpenseGroup(failure: .duplicateTransfer(transfer: "transfer-17"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.unknownTransfer(id("transfer-25")), detail: "detail"),
        generated: .ExpenseGroup(failure: .unknownTransfer(transfer: "transfer-25"), detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.busy, detail: "detail"),
        generated: .ExpenseGroup(failure: .busy, detail: "detail")
    ),
    .init(
        expected: .expenseGroup(.overflow, detail: "detail"),
        generated: .ExpenseGroup(failure: .overflow, detail: "detail")
    ),
    .init(
        expected: .language(.invalidLanguage, detail: "detail"),
        generated: .Language(failure: .invalidLanguage, detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.invalidCharacter), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .invalidCharacter), detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.invalidFormat), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .invalidFormat), detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.unknownCountry), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .unknownCountry), detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.wrongLength(expected: 24, found: 22)), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .wrongLength(expected: 24, found: 22)), detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.invalidStructure), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .invalidStructure), detail: "detail")
    ),
    .init(
        expected: .paymentAccount(.invalidIBAN(.invalidChecksum), detail: "detail"),
        generated: .PaymentAccount(failure: .invalidIban(reason: .invalidChecksum), detail: "detail")
    ),
    .init(
        expected: .mismatchedRecord(.ibanCountryCode, detail: "detail"),
        generated: .MismatchedRecord(field: .ibanCountryCode, detail: "detail")
    ),
    .init(
        expected: .mismatchedRecord(.phoneInternational, detail: "detail"),
        generated: .MismatchedRecord(field: .phoneInternational, detail: "detail")
    ),
    .init(
        expected: .mismatchedRecord(.currencyDetails, detail: "detail"),
        generated: .MismatchedRecord(field: .currencyDetails, detail: "detail")
    ),
    .init(
        expected: .invalidJSON(line: 1, column: 2, detail: "detail"),
        generated: .InvalidJson(line: 1, column: 2, detail: "detail")
    ),
    .init(
        expected: .cancelled(detail: "detail"),
        generated: .Cancelled(detail: "detail")
    ),
    .init(
        expected: .released(detail: "detail"),
        generated: .Released(detail: "detail")
    )
]

/// A conversion that reached another case or failure, dropped what the failure holds, looked a
/// currency up again by its code, or lost the message would show an app another failure than
/// the library's.
@Test
private func everyFailureOfTheGeneratedCodeConvertsToItsCase() {
    #expect(74 == conversions.count)

    for conversion in conversions {
        let error: Eranos.EranosError = .init(conversion.generated)
        #expect(error == conversion.expected)
        #expect("detail" == error.detail)
        #expect("detail" == error.errorDescription)
    }
}
