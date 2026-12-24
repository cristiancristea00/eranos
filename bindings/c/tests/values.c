// The tests of the values: text, currencies, amounts, rates, percentages, parts, quantities, line totals and discounts,
// dates and times, contact details and accounts, identifiers, and enumerators.

#include "eranos.h"
#include "support.h"
#include "tests.h"

#include <math.h>
#include <setjmp.h>
#include <signal.h>
#include <stddef.h>
#include <stdint.h>
#include <string.h>

/// A text that kept what an earlier call wrote, or lost its end, would print one value after another.
void aTextHoldsWhatTheLastCallWrote(Check *const check) {
    EranosText *const text = eranosTextCreate();
    checkThat(check, isText(text, "") && 0U == eranosTextLength(text), "a text starts empty");

    EranosMoney *const price = euros(1'250);
    eranosMoneyFormat(price, text);
    checkThat(check, isText(text, "12.50 EUR") && eranosTextLength(text) == strlen("12.50 EUR"), "the amount as the library writes it");

    EranosCurrency *const currency = eranosMoneyCurrency(price);
    eranosCurrencyCode(currency, text);
    checkThat(check, isText(text, "EUR"), "a second call replaces the first's text");

    eranosCurrencyDestroy(currency);
    eranosMoneyDestroy(price);
    eranosTextDestroy(text);
}

/// A currency with another name or number of decimal places would format every amount in it wrongly, and a list that missed one would hide it.
void aCurrencyHoldsWhatTheLibraryKnowsOfIt(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosCurrency *euro = nullptr;
    checkSucceeded(check, eranosCurrencyOf("EUR", &euro), "the euro is listed");

    eranosCurrencyCode(euro, text);
    checkThat(check, isText(text, "EUR"), "its code");

    eranosCurrencyName(euro, text);
    checkThat(check, isText(text, "Euro"), "its name");
    checkThat(check, 2 == eranosCurrencyDecimalPlaces(euro) && 978 == eranosCurrencyNumericCode(euro), "its decimal places and number");
    eranosCurrencyDestroy(euro);

    EranosCurrency *unknown = nullptr;
    checkThat(check,
              isFailure(eranosCurrencyOf("XYZ", &unknown), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_UNKNOWN_CURRENCY) && nullptr == unknown,
              "an unknown code is refused, and gives no currency");

    EranosCurrencyList *const all = eranosCurrencyListAll();
    checkThat(check, !eranosCurrencyListIsEmpty(all) && 100U < eranosCurrencyListLength(all), "the library lists every currency");

    EranosCurrency *const first = eranosCurrencyListGet(all, 0U);
    checkThat(check, nullptr != first && nullptr == eranosCurrencyListGet(all, eranosCurrencyListLength(all)), "a list ends at its length");

    eranosCurrencyDestroy(first);
    eranosCurrencyListDestroy(all);
    eranosTextDestroy(text);
}

/// Bytes that are not UTF-8, passed on, would reach the library as text it cannot hold; a null pointer would crash it.
void textThatIsNotUtf8IsRefusedAndNullReadsAsEmpty(Check *const check) {
    EranosCurrency *currency = nullptr;
    checkThat(check, isKind(eranosCurrencyOf("\xff", &currency), ERANOS_ERROR_KIND_INVALID_TEXT), "the bytes are refused as text");
    checkThat(check, isFailure(eranosCurrencyOf(nullptr, &currency), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_UNKNOWN_CURRENCY),
              "a null pointer reads as the empty code, which is no currency");
}

/// An amount that parsed, formatted, or added otherwise than the library does would show one number and store another.
void anAmountParsesFormatsAndAdds(Check *const check) {
    EranosCurrency *euro = nullptr;
    checkSucceeded(check, eranosCurrencyOf("EUR", &euro), "the euro is listed");

    EranosMoney *price = nullptr;
    checkSucceeded(check, eranosMoneyParse("12.5", euro, &price), "12.5 is an amount of euros");

    EranosMoney *const quarter = euros(250);
    EranosMoney *sum = nullptr;
    checkSucceeded(check, eranosMoneyAdd(price, quarter, &sum), "two amounts in euros add");
    checkThat(check, isAmount(sum, 1'500, "EUR"), "12.50 EUR and 2.50 EUR make 15.00 EUR");

    EranosMoney *difference = nullptr;
    checkSucceeded(check, eranosMoneySubtract(price, quarter, &difference), "and subtract");
    checkThat(check, isAmount(difference, 1'000, "EUR"), "12.50 EUR less 2.50 EUR is 10.00 EUR");

    EranosMoney *const zero = eranosMoneyZero(euro);
    checkThat(check, eranosMoneyIsZero(zero) && !eranosMoneyIsPositive(zero) && !eranosMoneyIsNegative(zero), "zero is neither above nor below it");
    checkThat(check, !eranosMoneyIsZero(price) && eranosMoneyIsPositive(price) && !eranosMoneyIsNegative(price), "12.50 EUR is above zero");

    EranosMoney *refund = nullptr;
    checkSucceeded(check, eranosMoneySubtract(zero, price, &refund), "a refund");
    checkThat(check, !eranosMoneyIsZero(refund) && !eranosMoneyIsPositive(refund) && eranosMoneyIsNegative(refund), "is below zero");
    checkThat(check, isAmount(zero, 0, "EUR"), "zero holds no minor units of the currency");
    eranosMoneyDestroy(refund);

    EranosMoney *const lei = amountOf(100, "RON");
    EranosMoney *none = nullptr;
    EranosError *const refused = eranosMoneyAdd(price, lei, &none);

    checkThat(check, holdsFailure(refused, ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_CURRENCY_MISMATCH) && nullptr == none, "two currencies");
    checkThat(check, isCurrency(eranosErrorLeft(refused), "EUR") && isCurrency(eranosErrorRight(refused), "RON"), "the error names both currencies");
    eranosErrorDestroy(refused);

    EranosMoney *const largest = euros(INT64_MAX);
    checkThat(check, isFailure(eranosMoneySubtract(lei, largest, &none), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_CURRENCY_MISMATCH),
              "a difference of two currencies");
    checkThat(check, isFailure(eranosMoneyAdd(largest, quarter, &none), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_OVERFLOW),
              "a sum out of range");

    EranosError *const precise = eranosMoneyParse("1.234", euro, &none);
    int64_t allowed = 0;
    checkThat(check,
              holdsFailure(precise, ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_TOO_MANY_DECIMALS) && eranosErrorAllowed(precise, &allowed) &&
                  2 == allowed && isCurrency(eranosErrorCurrency(precise), "EUR"),
              "the euro has two decimal places, which the error holds with the currency");
    checkThat(check, isKind(eranosMoneyParse("\xff", euro, &none), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == none, "an amount is text");

    eranosErrorDestroy(precise);
    eranosMoneyDestroy(largest);
    eranosMoneyDestroy(lei);
    eranosMoneyDestroy(quarter);
    eranosMoneyDestroy(price);
    eranosCurrencyDestroy(euro);
}

/// An amount or a failure that lost its currency would leave an app to look the currency up again before it shows a
/// name or the decimal places of a field.
void anAmountAndAFailureCarryTheirCurrency(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosMoney *const dinars = amountOf(1'234, "BHD");
    EranosCurrency *const dinar = eranosMoneyCurrency(dinars);

    eranosCurrencyName(dinar, text);
    checkThat(check, isText(text, "Bahraini Dinar") && 3 == eranosCurrencyDecimalPlaces(dinar) && 48 == eranosCurrencyNumericCode(dinar),
              "an amount holds its currency's name, decimal places, and number");

    EranosMoney *const copy = eranosMoneyCreate(5, dinar);
    checkThat(check, isAmount(copy, 5, "BHD"), "and makes another amount in it");

    EranosMoney *none = nullptr;
    EranosError *const precise = eranosMoneyParse("1.2345", dinar, &none);
    EranosCurrency *const refused = eranosErrorCurrency(precise);

    checkThat(check, holdsFailure(precise, ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_TOO_MANY_DECIMALS) && nullptr != refused,
              "a failure holds the currency");

    eranosCurrencyName(refused, text);
    checkThat(check, isText(text, "Bahraini Dinar") && 3 == eranosCurrencyDecimalPlaces(refused), "with its name and decimal places");

    eranosCurrencyDestroy(refused);
    eranosErrorDestroy(precise);
    eranosCurrencyDestroy(dinar);
    eranosMoneyDestroy(dinars);
    eranosTextDestroy(text);
}

/// An amount written with other decimal places than its currency's would show a price ten or a hundred times its value.
void anAmountFormatsWithItsCurrencysDecimalPlaces(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosMoney *const yen = amountOf(1'234, "JPY");

    eranosMoneyFormat(yen, text);
    checkThat(check, isText(text, "1234 JPY"), "the yen has none");

    eranosMoneyDestroy(yen);
    eranosTextDestroy(text);
}

/// An app that holds amounts as doubles would get other cents from the C layer than the library rounds to, or an amount back from NaN.
void amountsConvertFromDoublesAsTheLibraryConvertsThem(Check *const check) {
    EranosCurrency *const euro = currencyOf("EUR");
    EranosMoney *money = nullptr;
    checkSucceeded(check, eranosMoneyFromDouble(1.005, euro, &money), "1.005 is an amount of euros");
    checkThat(check, isAmount(money, 101, "EUR"), "1.005 EUR is 1.01 EUR, though the double nearest 1.005 lies below it");

    EranosError *const notFinite = eranosMoneyFromDouble(NAN, euro, &money);
    checkThat(check, holdsFailure(notFinite, ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_NOT_FINITE) && nullptr == money,
              "NaN is no amount, and gives none");

    EranosText *const text = eranosTextCreate();
    eranosErrorMessage(notFinite, text);
    checkThat(check, isText(text, "the number is not finite"), "the message names the failure");

    eranosErrorDestroy(notFinite);
    eranosTextDestroy(text);
    eranosCurrencyDestroy(euro);
}

/// A rate, a percentage, or a number of parts read otherwise than the library reads it would divide or convert otherwise
/// than an app shows, and a check that took what the library refuses would let an app build a split that fails only when added.
void ratesPercentagesAndPartsParseFormatAndCheckAsTheLibraryDoes(Check *const check) {
    EranosText *const text = eranosTextCreate();
    checkSucceeded(check, eranosExchangeRateParse("4.970", text), "a rate parses");
    checkThat(check, isText(text, "4.97"), "and is written without trailing zeros");
    checkThat(check, isKind(eranosExchangeRateParse("\xff", text), ERANOS_ERROR_KIND_INVALID_TEXT) && isText(text, ""), "a rate is text");
    checkThat(check, isFailure(eranosExchangeRateParse("0", text), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_EXCHANGE_RATE),
              "a rate is positive");

    EranosMoney *const lei = amountOf(2, "RON");
    EranosMoney *converted = nullptr;
    checkSucceeded(check, eranosExchangeRateConvert("0.25", lei, "EUR", &converted), "an amount converts");
    checkThat(check, isAmount(converted, 1, "EUR"), "0.02 RON at 0.25 is 0.01 EUR, rounded half away from zero");
    checkThat(check, isKind(eranosExchangeRateConvert("\xff", lei, "EUR", &converted), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == converted,
              "a rate to convert at is text");
    checkThat(check, isKind(eranosExchangeRateConvert("0.25", lei, "\xff", &converted), ERANOS_ERROR_KIND_INVALID_TEXT), "a currency's code is text");
    checkThat(check,
              isFailure(eranosExchangeRateConvert("0.25", lei, "XYZ", &converted), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_UNKNOWN_CURRENCY) &&
                  nullptr == converted,
              "and one the library lists, or nothing is converted");

    int32_t basisPoints = 0;
    checkSucceeded(check, eranosPercentageParse("12.5 %", &basisPoints), "a percentage parses");

    eranosPercentageFormat(basisPoints, text);
    checkThat(check, 1'250 == basisPoints && isText(text, "12.5%"), "12.5 % is 1250 basis points");
    checkThat(check,
              isFailure(eranosPercentageParse("half", &basisPoints), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_PERCENTAGE) &&
                  0 == basisPoints,
              "a word is no percentage, and gives none");
    checkSucceeded(check, eranosPercentageCheck(0), "0 % is a percentage");
    checkThat(check, isFailure(eranosPercentageCheck(-1), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_PERCENTAGE), "a negative one is not");

    basisPoints = 1;
    checkThat(check, isKind(eranosPercentageParse("\xff", &basisPoints), ERANOS_ERROR_KIND_INVALID_TEXT) && 0 == basisPoints, "a percentage is text");

    int32_t hundredths = 0;
    checkSucceeded(check, eranosPartsParse("0.5", &hundredths), "parts parse");

    eranosPartsFormat(hundredths, text);
    checkThat(check, 50 == hundredths && isText(text, "0.5"), "half a part is 50 hundredths");
    checkThat(check, isKind(eranosPartsParse("\xff", &hundredths), ERANOS_ERROR_KIND_INVALID_TEXT) && 0 == hundredths, "parts are text");
    checkThat(check, isFailure(eranosPartsParse("half", &hundredths), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_PARTS),
              "a word is no parts");
    checkSucceeded(check, eranosPartsCheck(1), "a hundredth of a part is a number of parts");
    checkThat(check, isFailure(eranosPartsCheck(0), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_PARTS), "no parts are not");

    eranosMoneyDestroy(lei);
    eranosTextDestroy(text);
}

/// A rate, a percentage, or parts held as a double would become other digits in the C layer than in the library, or a refused one would
/// leave a value in the layer's integers.
void ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem(Check *const check) {
    EranosText *const text = eranosTextCreate();
    checkSucceeded(check, eranosExchangeRateFromDouble(0.1 + 0.2, text), "a rate converts");
    checkThat(check, isText(text, "0.30000000000000004"), "with every digit of the double's shortest form, since a rate has 18 decimal places");
    checkThat(check, isFailure(eranosExchangeRateFromDouble(0.0, text), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_EXCHANGE_RATE),
              "a rate is positive");

    int32_t basisPoints = 0;
    checkSucceeded(check, eranosPercentageFromDouble(0.1 + 0.2, &basisPoints), "a percentage converts");
    checkThat(check, 30 == basisPoints, "0.1 + 0.2, which is 0.30000000000000004 as a double, is 0.3 %, 30 basis points");
    checkThat(check,
              isFailure(eranosPercentageFromDouble(-1.0, &basisPoints), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_PERCENTAGE) &&
                  0 == basisPoints,
              "a negative percentage is not one, and gives none");

    int32_t hundredths = 0;
    checkSucceeded(check, eranosPartsFromDouble(1.005, &hundredths), "parts convert");
    checkThat(check, 101 == hundredths, "1.005 parts are 101 hundredths");
    checkThat(check,
              isFailure(eranosPartsFromDouble(0.004, &hundredths), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_PARTS) && 0 == hundredths,
              "0.004 rounds to no parts, which are not a number of parts, and gives none");

    eranosTextDestroy(text);
}

/// A quantity read, converted, or written otherwise than the library does would bill a line for another amount than the library divides, a refused
/// one would leave a value in the layer's integers, and a check that took what the library refuses would let an app build an item that fails only
/// when added.
void quantitiesParseConvertFormatAndCheckAsTheLibraryDoes(Check *const check) {
    EranosText *const text = eranosTextCreate();
    int64_t tenThousandths = 0;
    checkSucceeded(check, eranosQuantityParse("0.452", &tenThousandths), "a quantity parses");

    eranosQuantityFormat(tenThousandths, text);
    checkThat(check, 4'520 == tenThousandths && isText(text, "0.452"), "0.452 is 4520 ten-thousandths");
    checkThat(check,
              isFailure(eranosQuantityParse("0.00005", &tenThousandths), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_QUANTITY) &&
                  0 == tenThousandths,
              "a quantity has at most four decimal places, and one with more gives none");
    checkThat(check, isKind(eranosQuantityParse("\xff", &tenThousandths), ERANOS_ERROR_KIND_INVALID_TEXT), "a quantity's text is text");
    checkSucceeded(check, eranosQuantityFromWhole(3, &tenThousandths), "whole units make a quantity");
    checkThat(check, 30'000 == tenThousandths, "3 units are 30000 ten-thousandths");
    checkThat(check,
              isFailure(eranosQuantityFromWhole(0, &tenThousandths), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_QUANTITY) &&
                  0 == tenThousandths,
              "no units are no quantity, and give none");
    checkSucceeded(check, eranosQuantityFromDouble(0.45205, &tenThousandths), "a double converts");
    checkThat(check, 4'521 == tenThousandths, "0.45205 rounds half away from zero to 4521 ten-thousandths");
    checkThat(check,
              isFailure(eranosQuantityFromDouble(0.00004, &tenThousandths), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_QUANTITY) &&
                  0 == tenThousandths,
              "0.00004 rounds to no quantity, and gives none");
    checkSucceeded(check, eranosQuantityCheck(1), "a ten-thousandth of a unit is a quantity");
    checkThat(check, isFailure(eranosQuantityCheck(0), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_QUANTITY), "no quantity is not");

    eranosTextDestroy(text);
}

/// A line total the layer multiplied itself would round a fractional quantity otherwise than the library, which divides the line, and so show an
/// app a receipt that does not add up to the shares.
void anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero(Check *const check) {
    EranosMoney *const fortyTwo = euros(4'200);
    EranosSplit *const ana = equally("ana", nullptr);

    EranosExpenseItem *item = nullptr;
    checkSucceeded(check, eranosExpenseItemCreate("Cheese", fortyTwo, ana, &item), "an item");

    EranosMoney *lineTotal = nullptr;
    checkSucceeded(check, eranosExpenseItemLineTotal(item, &lineTotal), "an item has a line total");
    checkThat(check, isAmount(lineTotal, 4'200, "EUR"), "one unit, by default, costs the unit price");

    eranosExpenseItemSetQuantity(item, 20'000);
    checkSucceeded(check, eranosExpenseItemLineTotal(item, &lineTotal), "whole units have a line total");
    checkThat(check, isAmount(lineTotal, 8'400, "EUR"), "2 at 42.00 EUR are 84.00 EUR, exactly");

    eranosExpenseItemSetQuantity(item, 3'500);
    checkSucceeded(check, eranosExpenseItemLineTotal(item, &lineTotal), "a fraction of a unit has a line total");
    checkThat(check, isAmount(lineTotal, 1'470, "EUR"), "0.35 at 42.00 EUR is 14.70 EUR");

    EranosMoney *const one = euros(100);
    eranosExpenseItemSetUnitPrice(item, one);
    eranosExpenseItemSetQuantity(item, 3'350);
    checkSucceeded(check, eranosExpenseItemLineTotal(item, &lineTotal), "and so does one that rounds");
    checkThat(check, isAmount(lineTotal, 34, "EUR"), "0.335 at 1.00 EUR is 33.5 cents, which rounds half away from zero to 0.34 EUR");

    eranosExpenseItemSetQuantity(item, 0);
    checkThat(check,
              isFailure(eranosExpenseItemLineTotal(item, &lineTotal), ERANOS_ERROR_KIND_MONEY, ERANOS_FAILURE_MONEY_INVALID_QUANTITY) &&
                  nullptr == lineTotal,
              "an item of no quantity has no line total");

    eranosMoneyDestroy(one);
    eranosExpenseItemDestroy(item);
    eranosSplitDestroy(ana);
    eranosMoneyDestroy(fortyTwo);
}

/// A discount of @p value, which it destroys, off @p scope.
[[nodiscard]] static EranosDiscount *discountOf(EranosDiscountValue *const value, EranosDiscountScope const scope) {
    EranosDiscount *const discount = eranosDiscountCreate(value);
    eranosDiscountSetScope(discount, scope);
    eranosDiscountValueDestroy(value);

    return discount;
}

/// A discount of @p basisPoints basis points off @p scope.
[[nodiscard]] static EranosDiscount *percentageOff(int32_t const basisPoints, EranosDiscountScope const scope) {
    return discountOf(eranosDiscountValueCreatePercentage(basisPoints), scope);
}

/// A discount of @p minorUnits minor units of the currency of the ISO 4217 code @p code off @p scope.
[[nodiscard]] static EranosDiscount *amountOff(int64_t const minorUnits, char const *const code, EranosDiscountScope const scope) {
    EranosMoney *const amount = amountOf(minorUnits, code);
    EranosDiscount *const discount = discountOf(eranosDiscountValueCreateFixed(amount), scope);

    eranosMoneyDestroy(amount);

    return discount;
}

/// A line of @p tenThousandths ten-thousandths of a unit at @p cents euro cents a unit, which Ana had, with @p discount, which it destroys, unless
/// nullptr.
// NOLINTNEXTLINE(bugprone-easily-swappable-parameters): the unit price, then the quantity, in the order of the item's fields.
[[nodiscard]] static EranosExpenseItem *lineOf(int64_t const cents, int64_t const tenThousandths, EranosDiscount *const discount) {
    EranosMoney *const unitPrice = euros(cents);
    EranosSplit *const ana = equally("ana", nullptr);

    EranosExpenseItem *item = nullptr;
    eranosErrorDestroy(eranosExpenseItemCreate("Cheese", unitPrice, ana, &item));
    eranosExpenseItemSetQuantity(item, tenThousandths);

    if (nullptr != discount) {
        eranosExpenseItemSetDiscount(item, discount);
    }

    eranosDiscountDestroy(discount);
    eranosSplitDestroy(ana);
    eranosMoneyDestroy(unitPrice);

    return item;
}

/// The totals of a line, in euro cents.
typedef struct LineTotals {
    /// The unit price times the quantity.
    int64_t lineTotalBeforeDiscount;
    /// What the discount takes off.
    int64_t discountAmount;
    /// What the line comes to.
    int64_t lineTotal;
} LineTotals;

/// Whether the library computes @p expected for @p item, which it destroys.
[[nodiscard]] static bool totalsAre(EranosExpenseItem *const item, LineTotals const expected) {
    EranosMoney *lineTotalBeforeDiscount = nullptr;
    EranosMoney *discountAmount = nullptr;
    EranosMoney *lineTotal = nullptr;
    EranosError *const beforeError = eranosExpenseItemLineTotalBeforeDiscount(item, &lineTotalBeforeDiscount);
    EranosError *const discountError = eranosExpenseItemDiscountAmount(item, &discountAmount);
    EranosError *const lineError = eranosExpenseItemLineTotal(item, &lineTotal);
    bool const computed = nullptr == beforeError && nullptr == discountError && nullptr == lineError;
    bool const sameBefore = isAmount(lineTotalBeforeDiscount, expected.lineTotalBeforeDiscount, "EUR");
    bool const sameDiscount = isAmount(discountAmount, expected.discountAmount, "EUR");
    bool const sameLineTotal = isAmount(lineTotal, expected.lineTotal, "EUR");

    eranosErrorDestroy(lineError);
    eranosErrorDestroy(discountError);
    eranosErrorDestroy(beforeError);
    eranosExpenseItemDestroy(item);

    return computed && sameBefore && sameDiscount && sameLineTotal;
}

/// Whether every total of @p item, which it destroys, is refused with an error of @p kind with @p failure, and gives no amount.
[[nodiscard]] static bool totalsRefused(EranosExpenseItem *const item, EranosErrorKind const kind, EranosFailure const failure) {
    EranosMoney *lineTotalBeforeDiscount = nullptr;
    EranosMoney *discountAmount = nullptr;
    EranosMoney *lineTotal = nullptr;
    bool const refused = isFailure(eranosExpenseItemLineTotalBeforeDiscount(item, &lineTotalBeforeDiscount), kind, failure) &&
                         isFailure(eranosExpenseItemDiscountAmount(item, &discountAmount), kind, failure) &&
                         isFailure(eranosExpenseItemLineTotal(item, &lineTotal), kind, failure);
    bool const empty = nullptr == lineTotalBeforeDiscount && nullptr == discountAmount && nullptr == lineTotal;

    eranosMoneyDestroy(lineTotal);
    eranosMoneyDestroy(discountAmount);
    eranosMoneyDestroy(lineTotalBeforeDiscount);
    eranosExpenseItemDestroy(item);

    return refused && empty;
}

/// A discount that read back otherwise than it was made would take another amount off a line than the receipt shows, and one that started off each
/// unit would take a line's discount from every unit.
void aDiscountReadsBackAsItWasMadeAndStartsOffTheLine(Check *const check) {
    EranosMoney *const one = euros(100);
    EranosDiscountValue *const fixed = eranosDiscountValueCreateFixed(one);
    EranosDiscountValue *const half = eranosDiscountValueCreatePercentage(5'000);

    int32_t basisPoints = 0;
    checkThat(check,
              ERANOS_DISCOUNT_VALUE_KIND_FIXED == eranosDiscountValueKind(fixed) && isAmount(eranosDiscountValueAmount(fixed), 100, "EUR") &&
                  !eranosDiscountValueBasisPoints(fixed, &basisPoints),
              "a fixed discount holds its amount");
    checkThat(check,
              ERANOS_DISCOUNT_VALUE_KIND_PERCENTAGE == eranosDiscountValueKind(half) && eranosDiscountValueBasisPoints(half, &basisPoints) &&
                  5'000 == basisPoints && nullptr == eranosDiscountValueAmount(half),
              "a percentage discount holds its basis points");

    EranosDiscount *const discount = eranosDiscountCreate(fixed);
    EranosDiscountValue *const madeValue = eranosDiscountValue(discount);

    checkThat(check,
              ERANOS_DISCOUNT_SCOPE_LINE == eranosDiscountScope(discount) && ERANOS_DISCOUNT_VALUE_KIND_FIXED == eranosDiscountValueKind(madeValue),
              "a discount starts off the line");

    eranosDiscountSetValue(discount, half);
    eranosDiscountSetScope(discount, ERANOS_DISCOUNT_SCOPE_UNIT);

    EranosDiscountValue *const changedValue = eranosDiscountValue(discount);
    checkThat(check,
              ERANOS_DISCOUNT_SCOPE_UNIT == eranosDiscountScope(discount) && eranosDiscountValueBasisPoints(changedValue, &basisPoints) &&
                  5'000 == basisPoints,
              "a discount as set");

    EranosSplit *const ana = equally("ana", nullptr);
    EranosExpenseItem *item = nullptr;
    checkSucceeded(check, eranosExpenseItemCreate("Cheese", one, ana, &item), "an item");
    checkThat(check, nullptr == eranosExpenseItemDiscount(item), "an item starts without a discount");

    eranosExpenseItemSetDiscount(item, discount);
    EranosDiscount *const itemDiscount = eranosExpenseItemDiscount(item);
    EranosDiscountValue *const itemValue = nullptr == itemDiscount ? nullptr : eranosDiscountValue(itemDiscount);

    checkThat(check,
              nullptr != itemDiscount && ERANOS_DISCOUNT_SCOPE_UNIT == eranosDiscountScope(itemDiscount) && nullptr != itemValue &&
                  eranosDiscountValueBasisPoints(itemValue, &basisPoints) && 5'000 == basisPoints,
              "an item holds the discount it is given");

    eranosExpenseItemClearDiscount(item);
    checkThat(check, nullptr == eranosExpenseItemDiscount(item), "and clears it");

    eranosDiscountValueDestroy(itemValue);
    eranosDiscountDestroy(itemDiscount);
    eranosExpenseItemDestroy(item);
    eranosSplitDestroy(ana);
    eranosDiscountValueDestroy(changedValue);
    eranosDiscountValueDestroy(madeValue);
    eranosDiscountDestroy(discount);
    eranosDiscountValueDestroy(half);
    eranosDiscountValueDestroy(fixed);
    eranosMoneyDestroy(one);
}

/// A discount the layer took itself would round a line otherwise than the library, which divides it, and so show an app a receipt that does not
/// add up to the shares: off each unit, the library rounds each unit's discount, so 50 % off three units of 3.33 EUR leaves a cent less than 50 %
/// off their line.
void aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt(Check *const check) {
    checkThat(check,
              totalsAre(lineOf(333, 30'000, percentageOff(5'000, ERANOS_DISCOUNT_SCOPE_UNIT)),
                        (LineTotals){.lineTotalBeforeDiscount = 999, .discountAmount = 501, .lineTotal = 498}),
              "50 % off each of 3 at 3.33 EUR leaves 1.66 EUR a unit, 4.98 EUR");
    checkThat(check,
              totalsAre(lineOf(333, 30'000, percentageOff(5'000, ERANOS_DISCOUNT_SCOPE_LINE)),
                        (LineTotals){.lineTotalBeforeDiscount = 999, .discountAmount = 500, .lineTotal = 499}),
              "50 % off their line of 9.99 EUR is 5.00 EUR, rounded half away from zero, which leaves 4.99 EUR");
    checkThat(check,
              totalsAre(lineOf(300, 30'000, amountOff(100, "EUR", ERANOS_DISCOUNT_SCOPE_UNIT)),
                        (LineTotals){.lineTotalBeforeDiscount = 900, .discountAmount = 300, .lineTotal = 600}),
              "1.00 EUR off each of 3 at 3.00 EUR is 3.00 EUR off their line");
    checkThat(check,
              totalsAre(lineOf(300, 30'000, amountOff(100, "EUR", ERANOS_DISCOUNT_SCOPE_LINE)),
                        (LineTotals){.lineTotalBeforeDiscount = 900, .discountAmount = 100, .lineTotal = 800}),
              "1.00 EUR off their line of 9.00 EUR leaves 8.00 EUR");
    checkThat(check,
              totalsAre(lineOf(900, ERANOS_QUANTITY_ONE, percentageOff(10'000, ERANOS_DISCOUNT_SCOPE_LINE)),
                        (LineTotals){.lineTotalBeforeDiscount = 900, .discountAmount = 900, .lineTotal = 0}),
              "100 % off makes a free line");
    checkThat(check,
              totalsAre(lineOf(900, ERANOS_QUANTITY_ONE, amountOff(900, "EUR", ERANOS_DISCOUNT_SCOPE_UNIT)),
                        (LineTotals){.lineTotalBeforeDiscount = 900, .discountAmount = 900, .lineTotal = 0}),
              "and so does the whole price off its unit");
    checkThat(
        check,
        totalsAre(lineOf(900, ERANOS_QUANTITY_ONE, nullptr), (LineTotals){.lineTotalBeforeDiscount = 900, .discountAmount = 0, .lineTotal = 900}),
        "a line without a discount loses nothing");
}

/// A discount the library refuses, taken, would bill a line below zero or above its price, or mix currencies on one receipt; every total of the
/// item refuses it with the failure of the rule it breaks, and gives no amount.
void aDiscountTheLineCannotTakeIsRefusedByEveryTotal(Check *const check) {
    checkThat(check,
              totalsRefused(lineOf(900, ERANOS_QUANTITY_ONE, amountOff(-100, "EUR", ERANOS_DISCOUNT_SCOPE_LINE)), ERANOS_ERROR_KIND_EXPENSE,
                            ERANOS_FAILURE_EXPENSE_NEGATIVE_DISCOUNT),
              "a fixed discount below zero");
    checkThat(check,
              totalsRefused(lineOf(900, ERANOS_QUANTITY_ONE, percentageOff(10'001, ERANOS_DISCOUNT_SCOPE_LINE)), ERANOS_ERROR_KIND_EXPENSE,
                            ERANOS_FAILURE_EXPENSE_DISCOUNT_ABOVE_HUNDRED_PERCENT),
              "a percentage above 100 %");
    checkThat(check,
              totalsRefused(lineOf(900, ERANOS_QUANTITY_ONE, percentageOff(-1, ERANOS_DISCOUNT_SCOPE_LINE)), ERANOS_ERROR_KIND_MONEY,
                            ERANOS_FAILURE_MONEY_INVALID_PERCENTAGE),
              "a percentage below zero, which no percentage is");
    checkThat(check,
              totalsRefused(lineOf(900, ERANOS_QUANTITY_ONE, amountOff(1'000, "EUR", ERANOS_DISCOUNT_SCOPE_LINE)), ERANOS_ERROR_KIND_EXPENSE,
                            ERANOS_FAILURE_EXPENSE_DISCOUNT_ABOVE_PRICE),
              "10.00 EUR off a line of 9.00 EUR");
    checkThat(check,
              totalsRefused(lineOf(300, 30'000, amountOff(301, "EUR", ERANOS_DISCOUNT_SCOPE_UNIT)), ERANOS_ERROR_KIND_EXPENSE,
                            ERANOS_FAILURE_EXPENSE_DISCOUNT_ABOVE_PRICE),
              "3.01 EUR off each unit of 3.00 EUR, though their line is 9.00 EUR");
    checkThat(check,
              totalsRefused(lineOf(900, ERANOS_QUANTITY_ONE, amountOff(100, "RON", ERANOS_DISCOUNT_SCOPE_LINE)), ERANOS_ERROR_KIND_EXPENSE,
                            ERANOS_FAILURE_EXPENSE_CURRENCY_MISMATCH),
              "a fixed discount in another currency than the price");
}

/// The lines of the itemised expense @p id in @p group, which the caller destroys, or nullptr when the group holds none.
[[nodiscard]] static EranosExpenseItemList *linesOf(EranosExpenseGroup const *const group, char const *const id) {
    EranosExpense *expense = nullptr;
    eranosErrorDestroy(eranosExpenseGroupExpense(group, id, &expense));

    if (nullptr == expense) {
        return nullptr;
    }

    EranosExpenseSplit *const split = eranosExpenseSplit(expense);
    EranosExpenseItemList *const items = eranosExpenseSplitItems(split);

    eranosExpenseSplitDestroy(split);
    eranosExpenseDestroy(expense);

    return items;
}

/// The discount of the line at @p index of @p items, which the caller destroys, or nullptr when the line has none or the list ends before it.
[[nodiscard]] static EranosDiscount *discountAt(EranosExpenseItemList const *const items, size_t const index) {
    EranosExpenseItem *const item = nullptr == items ? nullptr : eranosExpenseItemListGet(items, index);

    if (nullptr == item) {
        return nullptr;
    }

    EranosDiscount *const discount = eranosExpenseItemDiscount(item);
    eranosExpenseItemDestroy(item);

    return discount;
}

/// Whether @p discount, which it destroys, takes @p basisPoints basis points off @p scope.
[[nodiscard]] static bool isPercentageOff(EranosDiscount *const discount, int32_t const basisPoints, EranosDiscountScope const scope) {
    if (nullptr == discount) {
        return false;
    }

    EranosDiscountValue *const value = eranosDiscountValue(discount);
    int32_t held = -1;
    bool const same = scope == eranosDiscountScope(discount) && eranosDiscountValueBasisPoints(value, &held) && basisPoints == held;

    eranosDiscountValueDestroy(value);
    eranosDiscountDestroy(discount);

    return same;
}

/// Whether @p discount, which it destroys, takes @p cents euro cents off @p scope.
[[nodiscard]] static bool isAmountOff(EranosDiscount *const discount, int64_t const cents, EranosDiscountScope const scope) {
    if (nullptr == discount) {
        return false;
    }

    EranosDiscountValue *const value = eranosDiscountValue(discount);
    bool const same = scope == eranosDiscountScope(discount) && isAmount(eranosDiscountValueAmount(value), cents, "EUR");

    eranosDiscountValueDestroy(value);
    eranosDiscountDestroy(discount);

    return same;
}

/// A discount lost or changed on its way through the group would bill a line at full price once an app reads the expense back, or take a unit's
/// discount off the line.
void aDiscountedLineReadsBackFromTheGroupAsItWasAdded(Check *const check) {
    Flat const flat = flatOf();
    EranosSplit *const both = equally(eranosTextData(flat.ana), eranosTextData(flat.bob));
    EranosExpenseItemList *const items = eranosExpenseItemListCreate();
    EranosMoney *const cheesePrice = euros(333);

    EranosExpenseItem *cheese = nullptr;
    checkSucceeded(check, eranosExpenseItemCreate("Cheese", cheesePrice, both, &cheese), "a line of cheese");

    eranosExpenseItemSetQuantity(cheese, 30'000);
    EranosDiscount *const halfOffEach = percentageOff(5'000, ERANOS_DISCOUNT_SCOPE_UNIT);
    eranosExpenseItemSetDiscount(cheese, halfOffEach);
    eranosExpenseItemListPush(items, cheese);

    EranosMoney *const winePrice = euros(900);
    EranosExpenseItem *wine = nullptr;
    checkSucceeded(check, eranosExpenseItemCreate("Wine", winePrice, both, &wine), "a line of wine");

    EranosDiscount *const oneOffTheLine = amountOff(100, "EUR", ERANOS_DISCOUNT_SCOPE_LINE);
    eranosExpenseItemSetDiscount(wine, oneOffTheLine);
    eranosExpenseItemListPush(items, wine);

    EranosMoney *const breadPrice = euros(200);
    EranosExpenseItem *bread = nullptr;
    checkSucceeded(check, eranosExpenseItemCreate("Bread", breadPrice, both, &bread), "a line of bread");

    eranosExpenseItemListPush(items, bread);
    EranosExpenseSplit *const split = eranosExpenseSplitCreateItemised(items);

    // The lines come to 4.98, 8.00, and 2.00 EUR.
    EranosMoney *const amount = euros(1'498);
    EranosCost *const cost = eranosCostCreateLocal(amount);
    EranosSplit *const payers = equally(eranosTextData(flat.ana), nullptr);

    EranosExpense *expense = nullptr;
    checkSucceeded(check, eranosExpenseCreate("Market", cost, payers, split, DAY, &expense), "an itemised expense");

    EranosText *const id = eranosTextCreate();
    checkSucceeded(check, eranosExpenseGroupAddExpense(flat.group, expense, id), "the group takes lines with discounts");

    EranosExpenseItemList *const lines = linesOf(flat.group, eranosTextData(id));
    checkThat(check, nullptr != lines && 3U == eranosExpenseItemListLength(lines), "and holds every line");
    checkThat(check, isPercentageOff(discountAt(lines, 0U), 5'000, ERANOS_DISCOUNT_SCOPE_UNIT), "50 % off each unit reads back as it went in");
    checkThat(check, isAmountOff(discountAt(lines, 1U), 100, ERANOS_DISCOUNT_SCOPE_LINE), "and so does 1.00 EUR off the line");
    checkThat(check, nullptr == discountAt(lines, 2U), "and a line at full price, without a discount");

    eranosExpenseItemListDestroy(lines);
    eranosTextDestroy(id);
    eranosExpenseDestroy(expense);
    eranosSplitDestroy(payers);
    eranosCostDestroy(cost);
    eranosMoneyDestroy(amount);
    eranosExpenseSplitDestroy(split);
    eranosExpenseItemDestroy(bread);
    eranosMoneyDestroy(breadPrice);
    eranosDiscountDestroy(oneOffTheLine);
    eranosExpenseItemDestroy(wine);
    eranosMoneyDestroy(winePrice);
    eranosDiscountDestroy(halfOffEach);
    eranosExpenseItemDestroy(cheese);
    eranosMoneyDestroy(cheesePrice);
    eranosExpenseItemListDestroy(items);
    eranosSplitDestroy(both);
    flatDestroy(flat);
}

/// A date or a time the calendar does not have, taken, would date an expense on a day that never was.
void datesAndTimesAreCheckedAndWritten(Check *const check) {
    EranosText *const text = eranosTextCreate();
    EranosCalendarDate date = {.year = 0, .month = 0, .day = 0};
    checkSucceeded(check, eranosCalendarDateParse("2026-09-23", &date), "a date parses");
    checkThat(check, 2026 == date.year && 9 == date.month && 23 == date.day, "into its year, month, and day");

    eranosCalendarDateFormat(date, text);
    checkThat(check, isText(text, "2026-09-23"), "and formats as the library writes it");
    checkSucceeded(check, eranosCalendarDateCheck(date), "a day of the calendar passes the check");

    constexpr EranosCalendarDate LEAP = {.year = 2026, .month = 2, .day = 30};
    checkThat(check, isFailure(eranosCalendarDateCheck(LEAP), ERANOS_ERROR_KIND_CALENDAR, ERANOS_FAILURE_CALENDAR_INVALID_DATE),
              "30 February does not");
    checkThat(check,
              isFailure(eranosCalendarDateParse("2026-02-30", &date), ERANOS_ERROR_KIND_CALENDAR, ERANOS_FAILURE_CALENDAR_INVALID_DATE) &&
                  0 == date.day,
              "parsed, it gives no date");

    date = DAY;
    checkThat(check,
              isKind(eranosCalendarDateParse("\xff", &date), ERANOS_ERROR_KIND_INVALID_TEXT) && 0 == date.year && 0 == date.month && 0 == date.day,
              "a date is text");

    EranosTimeOfDay time = {.hour = 1, .minute = 1};
    checkSucceeded(check, eranosTimeOfDayParse("18:30", &time), "a time parses");

    eranosTimeOfDayFormat(time, text);
    checkThat(check, 18 == time.hour && 30 == time.minute && isText(text, "18:30"), "into its hour and minute, and formats");
    checkSucceeded(check, eranosTimeOfDayCheck(time), "a time of day passes the check");

    constexpr EranosTimeOfDay MIDNIGHT = {.hour = 24, .minute = 0};
    checkThat(check, isFailure(eranosTimeOfDayCheck(MIDNIGHT), ERANOS_ERROR_KIND_CALENDAR, ERANOS_FAILURE_CALENDAR_INVALID_TIME), "hour 24 does not");
    checkThat(check, isFailure(eranosTimeOfDayParse("25:00", &time), ERANOS_ERROR_KIND_CALENDAR, ERANOS_FAILURE_CALENDAR_INVALID_TIME), "parsed");

    time.hour = 18;
    checkThat(check, isKind(eranosTimeOfDayParse("\xff", &time), ERANOS_ERROR_KIND_INVALID_TEXT) && 0 == time.hour, "a time is text");

    eranosTextDestroy(text);
}

/// Contact details and accounts kept as typed would differ from the same details typed otherwise, and a wrong one would pass.
void contactsAndAccountsAreCheckedAndMadeCanonical(Check *const check) {
    EranosText *const text = eranosTextCreate();
    checkSucceeded(check, eranosEmailParse(" ana@example.com ", text), "an email parses");
    checkThat(check, isText(text, "ana@example.com"), "trimmed");
    checkThat(check, isKind(eranosEmailParse("\xff", text), ERANOS_ERROR_KIND_INVALID_TEXT) && isText(text, ""), "an email is text");
    checkThat(check, isFailure(eranosEmailParse("ana", text), ERANOS_ERROR_KIND_CONTACT, ERANOS_FAILURE_CONTACT_INVALID_EMAIL),
              "an email has a domain");

    EranosPhoneNumber *phone = nullptr;
    checkSucceeded(check, eranosPhoneNumberParse("+40 712 345 678", &phone), "a phone number parses");

    eranosPhoneNumberE164(phone, text);
    checkThat(check, isText(text, "+40712345678"), "into its E.164 form");

    eranosPhoneNumberInternational(phone, text);
    checkThat(check, isText(text, "+40 712 345 678"), "and its international form, with spaces");
    eranosPhoneNumberDestroy(phone);
    checkThat(check,
              isFailure(eranosPhoneNumberParse("0712345678", &phone), ERANOS_ERROR_KIND_CONTACT, ERANOS_FAILURE_CONTACT_INVALID_PHONE_NUMBER) &&
                  nullptr == phone,
              "a phone number has a country code, and none is made without one");
    checkThat(check, isKind(eranosPhoneNumberParse("\xff", &phone), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == phone, "a phone number is text");

    EranosIban *iban = nullptr;
    checkSucceeded(check, eranosIbanParse("ro49 aaaa 1b31 0075 9384 0000", &iban), "an IBAN parses");

    eranosIbanIban(iban, text);
    checkThat(check, isText(text, "RO49AAAA1B31007593840000"), "into its electronic form");

    eranosIbanCountryCode(iban, text);
    checkThat(check, isText(text, "RO"), "and names its country, Romania");
    eranosIbanDestroy(iban);

    EranosError *const checksum = eranosIbanParse("RO49AAAA1B31007593840001", &iban);
    EranosIbanReason reason = ERANOS_IBAN_REASON_INVALID_FORMAT;
    checkThat(check,
              holdsFailure(checksum, ERANOS_ERROR_KIND_PAYMENT_ACCOUNT, ERANOS_FAILURE_PAYMENT_ACCOUNT_INVALID_IBAN) &&
                  eranosErrorReason(checksum, &reason) && ERANOS_IBAN_REASON_INVALID_CHECKSUM == reason && nullptr == iban,
              "an IBAN whose check digits do not match, and none is made");

    eranosErrorMessage(checksum, text);
    checkThat(check, isText(text, "invalid IBAN: the check digits do not match"), "the message names the failure, not the text");
    eranosErrorDestroy(checksum);

    EranosError *const length = eranosIbanParse("RO49AAAA1B3100759384000", &iban);
    int64_t expected = 0;

    int64_t found = 0;
    checkThat(check, eranosErrorExpectedLength(length, &expected) && 24 == expected && eranosErrorFoundLength(length, &found) && 23 == found,
              "an IBAN one character short holds both lengths");
    eranosErrorDestroy(length);
    checkThat(check, isKind(eranosIbanParse("\xff", &iban), ERANOS_ERROR_KIND_INVALID_TEXT) && nullptr == iban, "an IBAN is text");
    checkSucceeded(check, eranosUsernameParse(" ana.pays ", text), "a username parses");
    checkThat(check, isText(text, "ana.pays"), "trimmed");
    checkThat(check, isKind(eranosUsernameParse("\xff", text), ERANOS_ERROR_KIND_INVALID_TEXT) && isText(text, ""), "a username is text");
    checkThat(check, isFailure(eranosUsernameParse(" ", text), ERANOS_ERROR_KIND_PAYMENT_ACCOUNT, ERANOS_FAILURE_PAYMENT_ACCOUNT_EMPTY_USERNAME),
              "a blank username");
    checkSucceeded(check, eranosLanguageParse("pt-pt", text), "a language parses");
    checkThat(check, isText(text, "pt-PT"), "into its canonical tag");
    checkThat(check, isKind(eranosLanguageParse("\xff", text), ERANOS_ERROR_KIND_INVALID_TEXT) && isText(text, ""), "a language is text");
    checkThat(check, isFailure(eranosLanguageParse("not a tag", text), ERANOS_ERROR_KIND_LANGUAGE, ERANOS_FAILURE_LANGUAGE_INVALID_LANGUAGE),
              "no tag");

    eranosTextDestroy(text);
}

/// An identifier kept otherwise than it was written, trimmed or in another case, would no longer match the key the app gave, and text
/// the library refuses, taken, would fail every call that carries it; each refusal names the first rule the text breaks.
void anIdentifierIsCheckedAndKeptAsItIsWritten(Check *const check) {
    EranosText *const text = eranosTextCreate();
    checkSucceeded(check, eranosIdentifierParse("Ana-1", text), "an identifier parses");
    checkThat(check, isText(text, "Ana-1"), "as it is written, in its case");
    checkSucceeded(check, eranosIdentifierParse("caf\u00e9 \u2615", text), "an identifier of any text the rules accept");
    checkThat(check, isText(text, "caf\u00e9 \u2615"), "byte for byte");

    char letters[66] = {};
    memset(letters, 'a', sizeof letters - 1U);

    RefusedText const refused[] = {
        {.failure = ERANOS_FAILURE_ID_EMPTY, .text = ""},
        {.failure = ERANOS_FAILURE_ID_TOO_LONG, .text = letters},
        {.failure = ERANOS_FAILURE_ID_CONTROL_CHARACTER, .text = "a\tb"},
        {.failure = ERANOS_FAILURE_ID_SURROUNDING_WHITESPACE, .text = " ana"},
    };

    for (size_t index = 0U; sizeof refused / sizeof refused[0] > index; ++index) {
        checkThat(check, isFailure(eranosIdentifierParse(refused[index].text, text), ERANOS_ERROR_KIND_ID, refused[index].failure),
                  "text that breaks a rule");
    }

    checkThat(check, isKind(eranosIdentifierParse("\xff", text), ERANOS_ERROR_KIND_INVALID_TEXT), "bytes that are not UTF-8");

    eranosTextDestroy(text);
}

/// A generated identifier that repeated an earlier one would put a new entry in the place of another, and one the rules refused would fail
/// every call that carries it.
void aGeneratedIdentifierIsNewAndOneTheRulesAccept(Check *const check) {
    EranosText *const first = eranosTextCreate();
    EranosText *const second = eranosTextCreate();
    EranosText *const parsed = eranosTextCreate();

    eranosIdentifierGenerate(first);
    eranosIdentifierGenerate(second);
    checkThat(check, !isText(first, eranosTextData(second)), "two generated identifiers differ");
    checkSucceeded(check, eranosIdentifierParse(eranosTextData(first), parsed), "a generated identifier parses");
    checkThat(check, isText(parsed, eranosTextData(first)), "as it was generated");
    checkSucceeded(check, eranosIdentifierParse(eranosTextData(second), parsed), "and so does the next");
    checkThat(check, isText(parsed, eranosTextData(second)), "as it was generated");

    eranosTextDestroy(parsed);
    eranosTextDestroy(second);
    eranosTextDestroy(first);
}

/// A list of identifiers that reordered or dropped one would give a member's share to another.
void aListOfIdentifiersKeepsItsOrder(Check *const check) {
    EranosTextList *const list = eranosTextListCreate();
    checkThat(check, eranosTextListIsEmpty(list), "a list starts empty");
    checkSucceeded(check, eranosTextListPush(list, "first"), "text joins a list");
    checkThat(check, isKind(eranosTextListPush(list, "\xff"), ERANOS_ERROR_KIND_INVALID_TEXT) && 1U == eranosTextListLength(list),
              "bytes that are not UTF-8 do not");
    checkSucceeded(check, eranosTextListPush(list, "second"), "a second joins it");
    checkThat(check, listsMembers(list, "first", "second"), "the list holds both, in order");
}

/// Where a call that ends the program returns to in the test of it.
static sigjmp_buf refused;

/// Returns from the call that ended the program, so that the test goes on.
[[noreturn]] static void leaveTheCall([[maybe_unused]] int const number) { siglongjmp(refused, 1); }

/// Whether @p call ends the program when it runs on @p group.
[[nodiscard]] static bool endsTheProgram(void (*const call)(EranosExpenseGroup const *group), EranosExpenseGroup const *const group) {
    void (*const before)(int) = signal(SIGABRT, leaveTheCall);
    bool const ended = 0 != sigsetjmp(refused, 1);

    if (!ended) {
        call(group);
    }

    (void)signal(SIGABRT, before);

    return ended;
}

/// The number of no enumerator, as an app could have stored it.
static int const NO_ENUMERATOR = 9;

/// Settles by a strategy that is none.
static void settleByNoStrategy(EranosExpenseGroup const *const group) {
    EranosSettlementStrategy strategy = ERANOS_SETTLEMENT_STRATEGY_DIRECT;
    memcpy(&strategy, &NO_ENUMERATOR, sizeof strategy);

    EranosSettlementPlan *plan = nullptr;
    eranosErrorDestroy(eranosExpenseGroupSettlement(group, strategy, &plan));
}

/// Takes a discount off a scope that is none.
static void discountNoScope([[maybe_unused]] EranosExpenseGroup const *const group) {
    EranosDiscountScope scope = ERANOS_DISCOUNT_SCOPE_LINE;
    memcpy(&scope, &NO_ENUMERATOR, sizeof scope);
    eranosDiscountSetScope(nullptr, scope);
}

/// Shares a tip by a distribution that is none.
static void tipByNoDistribution([[maybe_unused]] EranosExpenseGroup const *const group) {
    EranosTipDistribution distribution = ERANOS_TIP_DISTRIBUTION_EQUAL;
    memcpy(&distribution, &NO_ENUMERATOR, sizeof distribution);
    eranosTipRuleSetDistribution(nullptr, distribution);
}

/// A number cast to an enumeration, such as one an app stored, would be undefined behaviour in the library; the program ends instead.
void aValueThatIsNoEnumeratorEndsTheProgram(Check *const check) {
    Flat const flat = flatOf();
    checkThat(check, endsTheProgram(settleByNoStrategy, flat.group), "a strategy that is none ends the program");
    checkThat(check, endsTheProgram(discountNoScope, flat.group), "a scope that is none ends the program");
    checkThat(check, endsTheProgram(tipByNoDistribution, flat.group), "a distribution that is none ends the program");

    flatDestroy(flat);
}
