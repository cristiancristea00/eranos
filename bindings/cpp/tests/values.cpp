// The tests of the values: currencies, amounts, rates, percentages, parts, quantities, dates and times, contact details
// and accounts, and identifiers.

#include "eranos.hpp"
// The generated class that the tests hold the layer's sums to.
#include "eranos/detail/EranosMoney.d.hpp"
#include "support.hpp"
#include "tests.hpp"

#include <algorithm>
#include <array>
#include <cstdint>
#include <expected>
#include <format>
#include <functional>
#include <limits>
#include <memory>
#include <optional>
#include <string_view>
#include <type_traits>
#include <utility>

namespace eranos::tests {
namespace {

/// Checks an identifier type: equal to its twin with one hash, different from another, and ordered by the bytes of its text, as the
/// library orders the entries it lists and as a map or a set of them expects.
template <typename Identifier> void checkIdentifier(Check &check, std::string_view const what) noexcept {
    Identifier const first{"0199a000-0000-7000-8000-000000000001"};
    Identifier const twin{first.value()};
    Identifier const second{"0199a000-0000-7000-8000-000000000002"};

    checkValue(check, first, twin, second, what);
    check.that(first < second && !(second < first), what);
    check.that(Identifier("ana") < Identifier("ana-1") && Identifier("Ana") != Identifier("ana"), what);
    check.that(Identifier("zoe") < Identifier("éva"), what);
    check.that(std::hash<Identifier>()(first) == std::hash<Identifier>()(twin), what);
    check.that("0199a000-0000-7000-8000-000000000001" == first.value(), what);
}

/// Checks the parse() of an identifier type: text the rules accept comes back as it is written, byte for byte and in its case, and text
/// they refuse is refused with the first rule it breaks.
template <typename Identifier> void checkParse(Check &check, std::string_view const what) noexcept {
    check.that(Identifier("Ana-1") == Identifier::parse("Ana-1"), what);
    check.that(Identifier("caf\u00e9 \u2615") == Identifier::parse("caf\u00e9 \u2615"), what);

    for (auto const &[failure, text] : refusedTexts()) {
        check.that(isFailure(refusal(Identifier::parse(text)), ErrorKind::ID, failure), what);
    }

    check.that(isFailure(refusal(Identifier::parse("\xff")), ErrorKind::INVALID_TEXT, std::nullopt), what);
}

/// Checks the generate() of an identifier type: two in a row differ, the second after the first in the order the library lists entries by, and
/// each is text that parse() accepts as it is.
template <typename Identifier> void checkGenerate(Check &check, std::string_view const what) noexcept {
    auto const first{Identifier::generate()};
    auto const second{Identifier::generate()};

    check.that(first != second && first < second, what);
    check.that(first == Identifier::parse(first.value()) && second == Identifier::parse(second.value()), what);
}

/// Whether @p computed, which the layer worked out, is what the library answered, @p answer: the same amount, or a refusal with the same failure.
[[nodiscard]] bool agrees(std::expected<Money, Error> const &computed,
                          std::expected<std::unique_ptr<detail::EranosMoney>, Error> const &answer) noexcept {
    if (!answer) {
        return isFailure(refusal(computed), answer.error().kind(), answer.error().failure());
    }

    return computed == detail::fromDetail(**answer);
}

} // namespace

/// A currency with another name or number of decimal places would format every amount in it wrongly.
void aCurrencyHoldsWhatTheLibraryKnowsOfIt(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    auto const yen{CurrencyCode::of("JPY").value()};

    check.that("EUR" == euro.code() && 2 == euro.decimalPlaces() && "Euro" == euro.name() && 978 == euro.numericCode(), "the euro's details");
    check.that(0 == yen.decimalPlaces(), "the yen has no decimal places");
    checkValue(check, euro, CurrencyCode::of("EUR").value(), yen, "currencies compare by code");
    check.that(euro < yen && !(yen < euro), "currencies order by code");
}

// A list of entries holds an amount in most of them, so an amount that carried its currency's text would copy it for each.
static_assert(std::is_trivially_copyable_v<Money> && sizeof(std::int64_t) + sizeof(void *) == sizeof(Money), "an amount is a number and a pointer");

/// A list that missed a currency or came out of order would hide one from the currency pickers of an app.
void everyCurrencyTheLibraryListsIsListedByCode(Check &check) noexcept {
    auto const all{CurrencyCode::all()};
    check.that(std::ranges::is_sorted(all), "the currencies are in the order of their codes");
    check.that(std::ranges::contains(all, CurrencyCode::of("EUR").value()), "the euro is listed");
}

/// A code the library does not list, taken, would make an amount no call can format.
void aCodeTheLibraryDoesNotListIsRefused(Check &check) noexcept {
    auto const unknown{refusal(CurrencyCode::of("XYZ"))};
    check.that(isFailure(unknown, ErrorKind::MONEY, Failure::MONEY_UNKNOWN_CURRENCY), "an unknown code is refused");
    check.that(unknown.has_value() && "unknown currency code" == unknown.value().message(), "the message names the failure, not the code");
}

/// An app that moved an error into its own type and then logged the one it had moved from would read through a null pointer.
void anErrorHoldsItsFailureAfterAMove(Check &check) noexcept {
    auto unknown{CurrencyCode::of("XYZ")};
    auto const moved{std::move(unknown).error()};
    // NOLINTNEXTLINE(bugprone-use-after-move): that the error still holds its failure is what the test checks.
    auto const &left{unknown.error()};
    check.that(ErrorKind::MONEY == left.kind() && moved.message() == left.message(), "both hold the failure");
}

/// Bytes that are not UTF-8, passed on, would reach the library as text it cannot hold.
void textThatIsNotUtf8IsRefusedBeforeTheLibrarySeesIt(Check &check) noexcept {
    auto const refused{refusal(CurrencyCode::of("\xff"))};
    check.that(isFailure(refused, ErrorKind::INVALID_TEXT, std::nullopt), "the bytes are refused as text");
}

/// An amount that parsed or formatted otherwise than the library does would show one number in an app and store another.
void anAmountParsesAndFormatsAsTheLibraryWritesIt(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    auto const price{Money::parse("12.5", euro).value()};

    check.that(price.currency == euro && 1'250 == price.minorUnits, "12.5 is 1250 cents");
    check.that("12.50 EUR" == price.toString(), "the amount formats with its currency");
    checkValue(check, price, Money(1'250, euro), Money(1'251, euro), "amounts compare by minor units and currency");
    check.that(isFailure(refusal(Money::parse("twelve", euro)), ErrorKind::MONEY, Failure::MONEY_INVALID_AMOUNT), "a word is no amount");

    auto const precise{refusal(Money::parse("1.234", euro))};
    check.that(isFailure(precise, ErrorKind::MONEY, Failure::MONEY_TOO_MANY_DECIMALS), "the euro has two decimal places");
    check.that(precise.has_value() && 2 == precise.value().allowed() && euro == precise.value().currency(),
               "the error holds the decimal places and the currency");
}

/// An amount or a failure that lost its currency would leave an app to look the currency up again before it shows a name or the
/// decimal places of a field.
void anAmountAndAFailureCarryTheirCurrency(Check &check) noexcept {
    auto const dinar{CurrencyCode::of("BHD").value()};
    auto const dinars{Money::parse("1.234", dinar).value()};

    check.that("Bahraini Dinar" == dinars.currency.name() && 3 == dinars.currency.decimalPlaces() && 48 == dinars.currency.numericCode(),
               "an amount the library made holds its currency's name, decimal places, and number");
    check.that(Money(5, dinars.currency).plus(dinars) == Money(1'239, dinar), "and makes another amount in it");

    auto const precise{refusal(Money::parse("1.2345", dinar))};
    check.that(precise.has_value() && precise.value().currency().has_value() && "Bahraini Dinar" == precise.value().currency().value().name() &&
                   3 == precise.value().currency().value().decimalPlaces(),
               "a failure holds the currency with its name and decimal places");

    Flat const flat{};
    check.that("Euro" == flat.group.currency().name() && 2 == flat.group.currency().decimalPlaces(), "and so does the group currency");
}

/// An amount written with other decimal places than its currency's would show a price ten or a hundred times its value.
void anAmountFormatsWithItsCurrencysDecimalPlaces(Check &check) noexcept {
    check.that("1234 JPY" == Money(1'234, CurrencyCode::of("JPY").value()).toString(), "the yen has none");
}

/// Arithmetic that mixed currencies or wrapped around would put a wrong total in a report.
void amountsInOneCurrencyAddAndSubtract(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    auto const lei{CurrencyCode::of("RON").value()};

    check.that(Money(1'000, euro).plus(Money(250, euro)) == Money(1'250, euro), "10.00 EUR and 2.50 EUR make 12.50 EUR");
    check.that(Money(1'000, euro).minus(Money(250, euro)) == Money(750, euro), "10.00 EUR less 2.50 EUR is 7.50 EUR");

    auto const mixed{refusal(Money(1, euro).plus(Money(1, lei)))};
    check.that(isFailure(mixed, ErrorKind::MONEY, Failure::MONEY_CURRENCY_MISMATCH), "amounts in two currencies do not add");
    check.that(mixed.has_value() && euro == mixed.value().left() && lei == mixed.value().right(), "the error names both currencies");

    auto const largest{Money(INT64_MAX, euro)};
    check.that(isFailure(refusal(largest.plus(Money(1, euro))), ErrorKind::MONEY, Failure::MONEY_OVERFLOW), "a sum out of range");

    auto const zero{Money::zero(euro)};
    check.that(Money(0, euro) == zero && zero.isZero() && !zero.isPositive() && !zero.isNegative(), "zero is neither above nor below it");
    check.that(!largest.isZero() && largest.isPositive() && !largest.isNegative(), "an amount above zero");
    check.that(!Money(-1, euro).isZero() && !Money(-1, euro).isPositive() && Money(-1, euro).isNegative(), "an amount below zero");
}

/// A sum or a difference that the layer worked out where the library refuses it would wrap an amount around, and one it refused where the library
/// gives it would lose an amount; the two agree on every pair of amounts at the ends of the range and around zero.
void amountsAddAndSubtractAsTheLibraryDoesUpToTheEndsOfTheRange(Check &check) noexcept {
    using Range = std::numeric_limits<std::int64_t>;
    constexpr std::array<std::int64_t, 9UZ> AMOUNTS{Range::min(), Range::min() + 1, -2, -1, 0, 1, 2, Range::max() - 1, Range::max()};
    auto const euro{CurrencyCode::of("EUR").value()};

    for (auto const first : AMOUNTS) {
        for (auto const second : AMOUNTS) {
            Money const left{first, euro};
            Money const right{second, euro};
            auto const sum{detail::expectedOf(detail::toDetail(left)->add(*detail::toDetail(right)))};
            auto const difference{detail::expectedOf(detail::toDetail(left)->subtract(*detail::toDetail(right)))};

            check.that(agrees(left.plus(right), sum), std::format("{} plus {}", first, second));
            check.that(agrees(left.minus(right), difference), std::format("{} minus {}", first, second));
        }
    }
}

/// An app that holds amounts as doubles would get other cents from the C++ layer than the library rounds to, or an amount back from NaN.
void amountsConvertFromDoublesAsTheLibraryConvertsThem(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    check.that(Money::fromDouble(1.005, euro) == Money(101, euro), "1.005 EUR is 1.01 EUR, though the double nearest 1.005 lies below it");

    auto const notFinite{refusal(Money::fromDouble(std::numeric_limits<double>::quiet_NaN(), euro))};
    check.that(isFailure(notFinite, ErrorKind::MONEY, Failure::MONEY_NOT_FINITE), "NaN is no amount");
    check.that(notFinite.has_value() && "the number is not finite" == notFinite.value().message(), "the message names the failure");
}

/// A rate that parsed or converted otherwise than the library does would change the share of every converted expense.
void aRateParsesAndConvertsAsTheLibraryDoes(Check &check) noexcept {
    auto const euro{CurrencyCode::of("EUR").value()};
    auto const lei{CurrencyCode::of("RON").value()};
    auto const rate{ExchangeRate::parse("4.970").value()};

    check.that("4.97" == rate.toString(), "the rate is written without trailing zeros");
    checkValue(check, rate, ExchangeRate::parse("4.97").value(), ExchangeRate::parse("5").value(), "rates compare by value");
    check.that(ExchangeRate::parse("0.25").value().convert(Money(2, lei), euro) == Money(1, euro),
               "0.02 RON at 0.25 is 0.01 EUR, rounded half away from zero");
    check.that(isFailure(refusal(ExchangeRate::parse("0")), ErrorKind::MONEY, Failure::MONEY_INVALID_EXCHANGE_RATE), "a rate is positive");

    auto const overflow{refusal(ExchangeRate::parse("2").value().convert(Money(INT64_MAX, lei), euro))};
    check.that(isFailure(overflow, ErrorKind::MONEY, Failure::MONEY_OVERFLOW), "a converted amount out of range");
}

/// A percentage or a number of parts read otherwise than the library reads it would divide a split otherwise than it shows, and one that
/// printed otherwise than the library writes it would show an app a number the library does not hold.
void percentagesAndPartsParseAndFormatAsTheLibraryDoes(Check &check) noexcept {
    auto const percentage{Percentage::parse("12.5 %").value()};
    check.that(1'250 == percentage.basisPoints && "12.5%" == percentage.toString(), "12.5 % is 1250 basis points");
    checkValue(check, percentage, Percentage{1'250}, Percentage{1'251}, "percentages compare by basis points");
    check.that(isFailure(refusal(Percentage::parse("half")), ErrorKind::MONEY, Failure::MONEY_INVALID_PERCENTAGE), "a word is no percentage");

    auto const parts{Parts::parse("0.5").value()};
    check.that(50 == parts.hundredths && "0.5" == parts.toString(), "half a part is 50 hundredths");
    checkValue(check, parts, Parts{50}, Parts{51}, "parts compare by hundredths");
    check.that(isFailure(refusal(Parts::parse("half")), ErrorKind::MONEY, Failure::MONEY_INVALID_PARTS), "a word is no number of parts");
}

/// A rate, a percentage, or parts held as a double would become other digits in the C++ layer than in the library, or a number too large for
/// the layer's integers would wrap.
void ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem(Check &check) noexcept {
    check.that("0.30000000000000004" == ExchangeRate::fromDouble(0.1 + 0.2).value().toString(),
               "a rate keeps every digit of the double's shortest form, since it has 18 decimal places");
    check.that(isFailure(refusal(ExchangeRate::fromDouble(0.0)), ErrorKind::MONEY, Failure::MONEY_INVALID_EXCHANGE_RATE), "a rate is positive");
    check.that(Percentage::fromDouble(0.1 + 0.2) == Percentage{30}, "0.1 + 0.2, which is 0.30000000000000004 as a double, is 0.3 %");
    check.that(isFailure(refusal(Percentage::fromDouble(30'000'000.0)), ErrorKind::MONEY, Failure::MONEY_INVALID_PERCENTAGE),
               "a percentage whose basis points do not fit 32 bits is not one");
    check.that(Parts::fromDouble(1.005) == Parts{101}, "1.005 parts are 101 hundredths");
    check.that(isFailure(refusal(Parts::fromDouble(0.004)), ErrorKind::MONEY, Failure::MONEY_INVALID_PARTS),
               "0.004 rounds to no parts, which are not a number of parts");
}

/// A quantity read, converted, or written otherwise than the library does would bill a line for another amount than the library divides, and a
/// number too large for the layer's integers would wrap.
void quantitiesParseConvertAndFormatAsTheLibraryDoes(Check &check) noexcept {
    auto const weight{Quantity::parse("0.452").value()};
    check.that(4'520 == weight.tenThousandths && "0.452" == weight.toString(), "0.452 is 4520 ten-thousandths");
    checkValue(check, weight, Quantity{4'520}, Quantity{4'521}, "quantities compare by ten-thousandths");
    check.that(isFailure(refusal(Quantity::parse("0.00005")), ErrorKind::MONEY, Failure::MONEY_INVALID_QUANTITY),
               "a quantity has at most four decimal places");
    check.that(isFailure(refusal(Quantity::parse("\xff")), ErrorKind::INVALID_TEXT, std::nullopt), "a quantity's text is text");
    check.that(Quantity::whole(3) == Quantity{30'000}, "3 units are 30000 ten-thousandths");
    check.that(isFailure(refusal(Quantity::whole(INT64_MAX)), ErrorKind::MONEY, Failure::MONEY_INVALID_QUANTITY),
               "units whose ten-thousandths do not fit 64 bits are no quantity");
    check.that(Quantity::fromDouble(0.45205) == Quantity{4'521}, "0.45205 rounds half away from zero to 4521 ten-thousandths");
    check.that(isFailure(refusal(Quantity::fromDouble(0.00004)), ErrorKind::MONEY, Failure::MONEY_INVALID_QUANTITY), "0.00004 rounds to no quantity");
    check.that(Quantity::whole(1) == Quantity{} && "1" == Quantity{}.toString(), "a quantity starts at the library's one unit, a whole number");
}

static_assert(10'000 == Quantity{}.tenThousandths, "a quantity of one unit is made at compile time");

/// A date or a time the calendar does not have, taken, would date an expense on a day that never was.
void datesAndTimesAreCheckedWhenMade(Check &check) noexcept {
    auto const date{CalendarDate::of(2026, 9, 23).value()};
    check.that(2026 == date.year() && 9 == date.month() && 23 == date.day() && "2026-09-23" == date.toString(), "the date's fields and text");
    checkValue(check, date, CalendarDate::parse("2026-09-23").value(), CalendarDate::of(2026, 9, 24).value(), "dates compare by day");
    check.that(isFailure(refusal(CalendarDate::of(2026, 2, 30)), ErrorKind::CALENDAR, Failure::CALENDAR_INVALID_DATE), "30 February");
    check.that(isFailure(refusal(CalendarDate::parse("2026-02-30")), ErrorKind::CALENDAR, Failure::CALENDAR_INVALID_DATE), "parsed");

    auto const time{TimeOfDay::of(18, 30).value()};
    check.that(18 == time.hour() && 30 == time.minute() && "18:30" == time.toString(), "the time's fields and text");
    checkValue(check, time, TimeOfDay::parse("18:30").value(), TimeOfDay::of(18, 31).value(), "times compare by minute");
    check.that(isFailure(refusal(TimeOfDay::of(24, 0)), ErrorKind::CALENDAR, Failure::CALENDAR_INVALID_TIME), "hour 24");
    check.that(isFailure(refusal(TimeOfDay::parse("25:00")), ErrorKind::CALENDAR, Failure::CALENDAR_INVALID_TIME), "parsed");
}

/// Contact details and accounts kept as typed would differ from the same details typed otherwise, and a wrong one would pass.
void contactsAndAccountsAreCheckedAndMadeCanonical(Check &check) noexcept {
    auto const email{Email::parse(" ana@example.com ").value()};
    check.that("ana@example.com" == email.toString(), "an email is trimmed");
    checkValue(check, email, Email::parse("ana@example.com").value(), Email::parse("bob@example.com").value(), "emails compare by text");
    check.that(isFailure(refusal(Email::parse("ana")), ErrorKind::CONTACT, Failure::CONTACT_INVALID_EMAIL), "an email has a domain");

    auto const phone{PhoneNumber::parse("+40 712 345 678").value()};
    check.that("+40 712 345 678" == phone.toString() && "+40 712 345 678" == phone.international() && "+40712345678" == phone.e164(),
               "a phone number prints the international form the library derives from it and holds its E.164 form");
    checkValue(check, phone, PhoneNumber::parse("+40712345678").value(), PhoneNumber::parse("+40712345679").value(),
               "phone numbers compare by number");

    auto const local{refusal(PhoneNumber::parse("0712345678"))};
    check.that(isFailure(local, ErrorKind::CONTACT, Failure::CONTACT_INVALID_PHONE_NUMBER), "a phone number has a country code");

    auto const iban{Iban::parse("ro49 aaaa 1b31 0075 9384 0000").value()};
    check.that("RO49AAAA1B31007593840000" == iban.toString() && "RO" == iban.countryCode(),
               "an IBAN holds its electronic form and the country code the library derives from it");
    checkValue(check, iban, Iban::parse("RO49AAAA1B31007593840000").value(), Iban::parse("GB82WEST12345698765432").value(), "IBANs compare by text");

    auto const checksum{refusal(Iban::parse("RO49AAAA1B31007593840001"))};
    check.that(isFailure(checksum, ErrorKind::PAYMENT_ACCOUNT, Failure::PAYMENT_ACCOUNT_INVALID_IBAN) &&
                   IbanReason::INVALID_CHECKSUM == checksum.value().reason(),
               "an IBAN whose check digits do not match");
    check.that(checksum.has_value() && "invalid IBAN: the check digits do not match" == checksum.value().message(), "the message");

    auto const length{refusal(Iban::parse("RO49AAAA1B3100759384000"))};
    check.that(length.has_value() && IbanReason::WRONG_LENGTH == length.value().reason() && 24 == length.value().expectedLength() &&
                   23 == length.value().foundLength(),
               "an IBAN one character short holds both lengths");

    auto const username{Username::parse(" ana.pays ").value()};
    check.that("ana.pays" == username.toString(), "a username is trimmed");
    checkValue(check, username, Username::parse("ana.pays").value(), Username::parse("bob.pays").value(), "usernames compare by text");
    check.that(isFailure(refusal(Username::parse(" ")), ErrorKind::PAYMENT_ACCOUNT, Failure::PAYMENT_ACCOUNT_EMPTY_USERNAME), "a blank username");

    auto const language{Language::parse("pt-pt").value()};
    check.that("pt-PT" == language.toString(), "a language tag is canonical");
    checkValue(check, language, Language::parse("pt-PT").value(), Language::parse("ro-RO").value(), "languages compare by tag");

    auto const tag{refusal(Language::parse("not a tag"))};
    check.that(isFailure(tag, ErrorKind::LANGUAGE, Failure::LANGUAGE_INVALID_LANGUAGE), "a language is a tag");
}

/// An identifier that compared or hashed otherwise than by its text would lose an entry in the maps and sets of an app, and one that
/// ordered otherwise than by its bytes would sort entries otherwise than the library lists them.
void everyIdentifierComparesAndHashesByItsText(Check &check) noexcept {
    checkIdentifier<ExpenseGroupId>(check, "a group's identifier");
    checkIdentifier<MemberId>(check, "a member's identifier");
    checkIdentifier<CategoryId>(check, "a category's identifier");
    checkIdentifier<ExpenseId>(check, "an expense's identifier");
    checkIdentifier<TransferId>(check, "a transfer's identifier");
}

/// An identifier kept otherwise than it was written, trimmed or in another case, would no longer match the key the app gave, and text the library
/// refuses, taken, would fail every call that carries it.
void everyIdentifierIsCheckedAndKeptAsItIsWritten(Check &check) noexcept {
    checkParse<ExpenseGroupId>(check, "a group's identifier");
    checkParse<MemberId>(check, "a member's identifier");
    checkParse<CategoryId>(check, "a category's identifier");
    checkParse<ExpenseId>(check, "an expense's identifier");
    checkParse<TransferId>(check, "a transfer's identifier");
}

/// A generated identifier that repeated an earlier one would put a new entry in the place of another, and one the rules refused would fail every
/// call that carries it.
void everyIdentifierTypeGeneratesANewIdentifierTheRulesAccept(Check &check) noexcept {
    checkGenerate<ExpenseGroupId>(check, "a group's identifier");
    checkGenerate<MemberId>(check, "a member's identifier");
    checkGenerate<CategoryId>(check, "a category's identifier");
    checkGenerate<ExpenseId>(check, "an expense's identifier");
    checkGenerate<TransferId>(check, "a transfer's identifier");
}

} // namespace eranos::tests
