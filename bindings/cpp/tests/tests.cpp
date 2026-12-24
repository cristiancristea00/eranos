// The tests of the C++ layer: every value, record, and alternative through its conversions, every group call in both
// forms, the read handle, the cancellation, and every error the library reports with what it holds. Each test is a
// claim, named for what it states, whose comment says what breaks in an app if it regresses; the file of its subject
// defines it, tests.hpp declares it, and the list below runs it. The program prints every claim that fails and ends with a
// failure status when one does.

#include "tests.hpp"

#include "eranos.hpp"
#include "support.hpp"

#include <array>
#include <cstddef>
#include <cstdio>
#include <cstdlib>
#include <optional>
#include <print>
#include <string_view>

namespace eranos::tests {
namespace {

/// An amount in a static object that outlives every other: its destructor runs last, as the program ends, and reads the amount's currency, which
/// the sanitizer reports if what the layer knows of the currencies was freed before.
class LastAmount final {
  public:
    inline LastAmount() noexcept = default;
    LastAmount(LastAmount const &) = delete;
    LastAmount(LastAmount &&) = delete;
    LastAmount &operator=(LastAmount const &) = delete;
    LastAmount &operator=(LastAmount &&) = delete;

    inline ~LastAmount() noexcept {
        if (!amount || "EUR" != amount->currency.code()) [[unlikely]] {
            std::abort();
        }
    }

    /// Keeps the amount. The first call, which main() makes before any test reads a currency, makes the object, so that it is destroyed last.
    ///
    /// @param last The amount to keep, or none
    static inline void keep(std::optional<Money> const last) noexcept {
        static LastAmount kept{};

        kept.amount = last;
    }

  private:
    std::optional<Money> amount{std::nullopt};
};

/// A test: its name, the claim it makes, and its body.
struct Test final {
  public:
    std::string_view name;
    void (*body)(Check &check) noexcept;
};

constexpr std::array TESTS{
    Test{.name = "aCurrencyHoldsWhatTheLibraryKnowsOfIt", .body = aCurrencyHoldsWhatTheLibraryKnowsOfIt},
    Test{.name = "everyCurrencyTheLibraryListsIsListedByCode", .body = everyCurrencyTheLibraryListsIsListedByCode},
    Test{.name = "aCodeTheLibraryDoesNotListIsRefused", .body = aCodeTheLibraryDoesNotListIsRefused},
    Test{.name = "anErrorHoldsItsFailureAfterAMove", .body = anErrorHoldsItsFailureAfterAMove},
    Test{.name = "textThatIsNotUtf8IsRefusedBeforeTheLibrarySeesIt", .body = textThatIsNotUtf8IsRefusedBeforeTheLibrarySeesIt},
    Test{.name = "anAmountParsesAndFormatsAsTheLibraryWritesIt", .body = anAmountParsesAndFormatsAsTheLibraryWritesIt},
    Test{.name = "anAmountAndAFailureCarryTheirCurrency", .body = anAmountAndAFailureCarryTheirCurrency},
    Test{.name = "anAmountFormatsWithItsCurrencysDecimalPlaces", .body = anAmountFormatsWithItsCurrencysDecimalPlaces},
    Test{.name = "amountsInOneCurrencyAddAndSubtract", .body = amountsInOneCurrencyAddAndSubtract},
    Test{
        .name = "amountsAddAndSubtractAsTheLibraryDoesUpToTheEndsOfTheRange",
        .body = amountsAddAndSubtractAsTheLibraryDoesUpToTheEndsOfTheRange,
    },
    Test{.name = "amountsConvertFromDoublesAsTheLibraryConvertsThem", .body = amountsConvertFromDoublesAsTheLibraryConvertsThem},
    Test{.name = "aRateParsesAndConvertsAsTheLibraryDoes", .body = aRateParsesAndConvertsAsTheLibraryDoes},
    Test{.name = "percentagesAndPartsParseAndFormatAsTheLibraryDoes", .body = percentagesAndPartsParseAndFormatAsTheLibraryDoes},
    Test{
        .name = "ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem",
        .body = ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem,
    },
    Test{.name = "quantitiesParseConvertAndFormatAsTheLibraryDoes", .body = quantitiesParseConvertAndFormatAsTheLibraryDoes},
    Test{.name = "datesAndTimesAreCheckedWhenMade", .body = datesAndTimesAreCheckedWhenMade},
    Test{.name = "contactsAndAccountsAreCheckedAndMadeCanonical", .body = contactsAndAccountsAreCheckedAndMadeCanonical},
    Test{.name = "everyIdentifierComparesAndHashesByItsText", .body = everyIdentifierComparesAndHashesByItsText},
    Test{.name = "everyIdentifierIsCheckedAndKeptAsItIsWritten", .body = everyIdentifierIsCheckedAndKeptAsItIsWritten},
    Test{.name = "everyIdentifierTypeGeneratesANewIdentifierTheRulesAccept", .body = everyIdentifierTypeGeneratesANewIdentifierTheRulesAccept},
    Test{.name = "everyRecordAndAlternativeEqualsItsTwinAndDiffersFromAnother", .body = everyRecordAndAlternativeEqualsItsTwinAndDiffersFromAnother},
    Test{.name = "anExpenseReadsBackAsItWasAdded", .body = anExpenseReadsBackAsItWasAdded},
    Test{
        .name = "anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule",
        .body = anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule,
    },
    Test{.name = "aTransferAndAMemberReadBackAsTheyWereAdded", .body = aTransferAndAMemberReadBackAsTheyWereAdded},
    Test{.name = "replacingAnEntryKeepsItsIdentifierAndReturnsItAsItWas", .body = replacingAnEntryKeepsItsIdentifierAndReturnsItAsItWas},
    Test{.name = "anEntryTheGroupDoesNotHoldIsNotReplaced", .body = anEntryTheGroupDoesNotHoldIsNotReplaced},
    Test{.name = "anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt", .body = anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt},
    Test{
        .name = "aMemberWhoseIdentifierIsNotTextRefusesTheSplitTheyAreIn",
        .body = aMemberWhoseIdentifierIsNotTextRefusesTheSplitTheyAreIn,
    },
    Test{.name = "removingAnEntryReturnsItAndForgetsIt", .body = removingAnEntryReturnsItAndForgetsIt},
    Test{.name = "aMemberInUseIsNotRemoved", .body = aMemberInUseIsNotRemoved},
    Test{.name = "anArchivedMemberJoinsNoNewExpense", .body = anArchivedMemberJoinsNoNewExpense},
    Test{.name = "theHelpersReadAnEntryAsTheLibraryDoes", .body = theHelpersReadAnEntryAsTheLibraryDoes},
    Test{.name = "anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero", .body = anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero},
    Test{.name = "aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt", .body = aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt},
    Test{.name = "aDiscountTheLineCannotTakeIsRefusedByEveryTotal", .body = aDiscountTheLineCannotTakeIsRefusedByEveryTotal},
    Test{.name = "aDiscountedLineReadsBackFromTheGroupAsItWasAdded", .body = aDiscountedLineReadsBackFromTheGroupAsItWasAdded},
    Test{.name = "aGroupHoldsItsDetailsAndChangesThem", .body = aGroupHoldsItsDetailsAndChangesThem},
    Test{.name = "theSummaryAndTheSharesAddUp", .body = theSummaryAndTheSharesAddUp},
    Test{.name = "eachStrategySettlesEveryBalance", .body = eachStrategySettlesEveryBalance},
    Test{.name = "everyStrategyConvertsToTheGeneratedOneAndBack", .body = everyStrategyConvertsToTheGeneratedOneAndBack},
    Test{.name = "aChangeOfCurrencyConvertsEveryEntry", .body = aChangeOfCurrencyConvertsEveryEntry},
    Test{.name = "aSavedGroupLoadsAsItWasSaved", .body = aSavedGroupLoadsAsItWasSaved},
    Test{.name = "anIdentifierThatIsNotOneIsRefusedByEveryLookup", .body = anIdentifierThatIsNotOneIsRefusedByEveryLookup},
    Test{.name = "aLookupOfAnIdentifierNothingHasFindsNone", .body = aLookupOfAnIdentifierNothingHasFindsNone},
    Test{.name = "everyErrorHoldsWhatItsFailureHolds", .body = everyErrorHoldsWhatItsFailureHolds},
    Test{.name = "everyAsynchronousCallReturnsWhatItsSynchronousFormReturns", .body = everyAsynchronousCallReturnsWhatItsSynchronousFormReturns},
    Test{.name = "anAsynchronousCallReportsTheErrorItsSynchronousFormReturns", .body = anAsynchronousCallReportsTheErrorItsSynchronousFormReturns},
    Test{.name = "aReaderReadsTheGroupUntilItIsReleased", .body = aReaderReadsTheGroupUntilItIsReleased},
    Test{.name = "aWriterReadsAndChangesTheGroupUntilItIsReleased", .body = aWriterReadsAndChangesTheGroupUntilItIsReleased},
    Test{
        .name = "aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas",
        .body = aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas,
    },
    Test{.name = "everyKindOfAsynchronousCallReportsItsCancellation", .body = everyKindOfAsynchronousCallReportsItsCancellation},
};

/// Runs every test and prints each claim that failed.
///
/// @return How many tests failed
[[nodiscard]] std::size_t runTests() noexcept {
    auto failed{0UZ};

    for (auto const &test : TESTS) {
        Check check{};
        test.body(check);

        for (auto const &claim : check.failed()) {
            std::println(stderr, "{}: {}", test.name, claim);
        }

        failed += check.failed().empty() ? 0 : 1;
    }

    std::println("{} of {} tests passed", TESTS.size() - failed, TESTS.size());

    return failed;
}

} // namespace
} // namespace eranos::tests

int main() noexcept {
    eranos::tests::LastAmount::keep(std::nullopt);
    auto const failed{eranos::tests::runTests()};
    eranos::tests::LastAmount::keep(eranos::Money::zero(eranos::CurrencyCode::of("EUR").value()));

    return 0UZ == failed ? EXIT_SUCCESS : EXIT_FAILURE;
}
