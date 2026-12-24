// The currency of an amount. An amount, the group currency, and a failure carry a currency as its
// numeric code, which the layer looks up in the library's list: a table that gave another
// currency for a code would show every amount in the wrong one. The tests build values of the
// generated code, so every name of the package is qualified.

@testable private import Eranos
private import EranosGenerated
private import Testing

/// An amount would come back in another currency than the one it crossed in, or a currency of the
/// list would differ from the one its code gives.
@Test
private func anAmountFindsItsCurrencyByTheNumericCode() throws {
    for currency in Eranos.CurrencyCode.all {
        let money: Eranos.Money = .init(minorUnits: -5, currency: currency)

        #expect(currency.numericCode == Int(money.generated.currency))
        #expect(currency == Eranos.Money(money.generated).currency)
        #expect(try currency == Eranos.CurrencyCode(code: currency.code))
    }

    let euro: Eranos.CurrencyCode = try .init(code: "EUR")

    #expect("Euro" == euro.name)
    #expect(978 == euro.numericCode)
    #expect(2 == euro.decimalPlaces)
}

/// A sum the layer worked out where the library refuses it would wrap an amount around, and one it
/// refused where the library gives it would lose an amount; the two agree on every pair of amounts
/// at the ends of the range and around zero.
@Test
private func amountsAddAndSubtractAsTheLibraryDoesUpToTheEndsOfTheRange() throws {
    let euro: Eranos.CurrencyCode = try .init(code: "EUR")
    let ends: [Int64] = [.min, .min + 1, -2, -1, 0, 1, 2, .max - 1, .max]

    for first in ends {
        for second in ends {
            let left: Eranos.Money = .init(minorUnits: first, currency: euro)
            let right: Eranos.Money = .init(minorUnits: second, currency: euro)
            let sum = Result { () throws(Eranos.EranosError) in
                try converting { try EranosGenerated.moneyAdd(left: left.generated, right: right.generated) }
            }
            let difference = Result { () throws(Eranos.EranosError) in
                try converting { try EranosGenerated.moneySubtract(left: left.generated, right: right.generated) }
            }

            #expect(sum.map(Eranos.Money.init) == Result { () throws(Eranos.EranosError) in try left.adding(right) })
            #expect(difference.map(Eranos.Money.init) == Result { () throws(Eranos.EranosError) in try left.subtracting(right) })
        }
    }
}

#if os(macOS)
    /// A numeric code of no currency would give an amount some currency, and show it in the wrong one;
    /// the layer ends the program instead. A test can start a second process on macOS alone.
    @Test
    private func aNumericCodeOfNoCurrencyEndsTheProgram() async {
        await #expect(processExitsWith: .failure) {
            _ = Eranos.CurrencyCode(0)
        }
    }
#endif
