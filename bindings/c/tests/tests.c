// The tests of the C layer: every value, record, and list through the functions that make and read it, every group call in
// both forms, the read handle, the cancellation, and every error the library reports with what it holds. Each test is a
// claim, named for what it states, whose comment says what breaks in an app if it regresses; the file of its subject defines
// it, tests.h declares it, and the list below runs it. The program prints every claim that fails and ends with a failure
// status when one does.

#include "tests.h"

#include "support.h"

#include <stddef.h>
#include <stdio.h>
#include <stdlib.h>

/// A test: its name, the claim it makes, and its body.
typedef struct Test {
    /// The test.
    void (*body)(Check *check);
    /// The test's name.
    char const *name;
} Test;

/// Runs every test and prints each claim that failed.
int main(void) {
    Test const tests[] = {
        {.body = aTextHoldsWhatTheLastCallWrote, .name = "aTextHoldsWhatTheLastCallWrote"},
        {.body = aCurrencyHoldsWhatTheLibraryKnowsOfIt, .name = "aCurrencyHoldsWhatTheLibraryKnowsOfIt"},
        {.body = textThatIsNotUtf8IsRefusedAndNullReadsAsEmpty, .name = "textThatIsNotUtf8IsRefusedAndNullReadsAsEmpty"},
        {.body = anAmountParsesFormatsAndAdds, .name = "anAmountParsesFormatsAndAdds"},
        {.body = anAmountAndAFailureCarryTheirCurrency, .name = "anAmountAndAFailureCarryTheirCurrency"},
        {.body = anAmountFormatsWithItsCurrencysDecimalPlaces, .name = "anAmountFormatsWithItsCurrencysDecimalPlaces"},
        {.body = amountsConvertFromDoublesAsTheLibraryConvertsThem, .name = "amountsConvertFromDoublesAsTheLibraryConvertsThem"},
        {.body = ratesPercentagesAndPartsParseFormatAndCheckAsTheLibraryDoes, .name = "ratesPercentagesAndPartsParseFormatAndCheckAsTheLibraryDoes"},
        {
            .body = ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem,
            .name = "ratesPercentagesAndPartsConvertFromDoublesAsTheLibraryConvertsThem",
        },
        {.body = quantitiesParseConvertFormatAndCheckAsTheLibraryDoes, .name = "quantitiesParseConvertFormatAndCheckAsTheLibraryDoes"},
        {
            .body = anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero,
            .name = "anItemsLineTotalIsTheLibrarysProductRoundedHalfAwayFromZero",
        },
        {.body = aDiscountReadsBackAsItWasMadeAndStartsOffTheLine, .name = "aDiscountReadsBackAsItWasMadeAndStartsOffTheLine"},
        {.body = aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt, .name = "aDiscountComesOffEachUnitOrOffTheLineAsTheLibraryTakesIt"},
        {.body = aDiscountTheLineCannotTakeIsRefusedByEveryTotal, .name = "aDiscountTheLineCannotTakeIsRefusedByEveryTotal"},
        {.body = aDiscountedLineReadsBackFromTheGroupAsItWasAdded, .name = "aDiscountedLineReadsBackFromTheGroupAsItWasAdded"},
        {.body = datesAndTimesAreCheckedAndWritten, .name = "datesAndTimesAreCheckedAndWritten"},
        {.body = contactsAndAccountsAreCheckedAndMadeCanonical, .name = "contactsAndAccountsAreCheckedAndMadeCanonical"},
        {.body = anIdentifierIsCheckedAndKeptAsItIsWritten, .name = "anIdentifierIsCheckedAndKeptAsItIsWritten"},
        {.body = aGeneratedIdentifierIsNewAndOneTheRulesAccept, .name = "aGeneratedIdentifierIsNewAndOneTheRulesAccept"},
        {.body = aListOfIdentifiersKeepsItsOrder, .name = "aListOfIdentifiersKeepsItsOrder"},
        {.body = everyShareOfASplitReadsBackAsItWasMade, .name = "everyShareOfASplitReadsBackAsItWasMade"},
        {.body = itemsTipsAndCostsReadBackAsTheyWereMade, .name = "itemsTipsAndCostsReadBackAsTheyWereMade"},
        {.body = anExpenseReadsBackEveryFieldItWasGiven, .name = "anExpenseReadsBackEveryFieldItWasGiven"},
        {.body = aTransferReadsBackEveryFieldItWasGiven, .name = "aTransferReadsBackEveryFieldItWasGiven"},
        {.body = aMemberAndTheirAccountsReadBackAsTheyWereGiven, .name = "aMemberAndTheirAccountsReadBackAsTheyWereGiven"},
        {.body = aCategoryReadsBackAsItWasGiven, .name = "aCategoryReadsBackAsItWasGiven"},
        {.body = everyBalanceFormatsAsTheLibraryWritesIt, .name = "everyBalanceFormatsAsTheLibraryWritesIt"},
        {.body = destroyingNullDoesNothing, .name = "destroyingNullDoesNothing"},
        {.body = aGroupHoldsItsDetailsAndChangesThem, .name = "aGroupHoldsItsDetailsAndChangesThem"},
        {.body = entriesComeAndGoThroughTheGroup, .name = "entriesComeAndGoThroughTheGroup"},
        {
            .body = anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule,
            .name = "anExpenseWithoutACategoryOrATipReadsBackInTheBuiltInOneWithTheNoTipRule",
        },
        {.body = anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt, .name = "anEntryKeepsTheAppsIdentifierAndNoOtherEntryTakesIt"},
        {
            .body = aPhoneNumberAndAnIbanComeBackFromTheGroupWithTheTextTheLibraryDerives,
            .name = "aPhoneNumberAndAnIbanComeBackFromTheGroupWithTheTextTheLibraryDerives",
        },
        {.body = anIdentifierThatIsNotOneIsRefusedByEveryLookup, .name = "anIdentifierThatIsNotOneIsRefusedByEveryLookup"},
        {.body = everyCallOfTheGroupRefusesTextThatIsNotUtf8, .name = "everyCallOfTheGroupRefusesTextThatIsNotUtf8"},
        {
            .body = aLookupOfAnIdentifierNothingHasReportsNoErrorAndNoObject,
            .name = "aLookupOfAnIdentifierNothingHasReportsNoErrorAndNoObject",
        },
        {.body = theParticipantsOfASplitAndOfAnExpenseAreTheirMembers, .name = "theParticipantsOfASplitAndOfAnExpenseAreTheirMembers"},
        {.body = anEntryTheGroupDoesNotHoldIsNeitherReplacedNorRemoved, .name = "anEntryTheGroupDoesNotHoldIsNeitherReplacedNorRemoved"},
        {.body = theSummaryAndTheSharesAddUp, .name = "theSummaryAndTheSharesAddUp"},
        {.body = eachStrategySettlesEveryBalance, .name = "eachStrategySettlesEveryBalance"},
        {.body = anExactPlanTooLargeToComputeIsRefused, .name = "anExactPlanTooLargeToComputeIsRefused"},
        {.body = aChangeOfCurrencyConvertsEveryEntry, .name = "aChangeOfCurrencyConvertsEveryEntry"},
        {.body = aSavedGroupLoadsAsItWasSaved, .name = "aSavedGroupLoadsAsItWasSaved"},
        {.body = everyErrorHoldsWhatItsFailureHolds, .name = "everyErrorHoldsWhatItsFailureHolds"},
        {.body = everyAsynchronousCallReportsWhatItsSynchronousFormReturns, .name = "everyAsynchronousCallReportsWhatItsSynchronousFormReturns"},
        {.body = everyAsynchronousCallRefusesTextThatIsNotUtf8, .name = "everyAsynchronousCallRefusesTextThatIsNotUtf8"},
        {.body = aReaderReadsTheGroupUntilItIsReleased, .name = "aReaderReadsTheGroupUntilItIsReleased"},
        {.body = aWriterReadsAndChangesTheGroupUntilItIsReleased, .name = "aWriterReadsAndChangesTheGroupUntilItIsReleased"},
        {.body = everyCallOfAReleasedWriterFails, .name = "everyCallOfAReleasedWriterFails"},
        {.body = everyCallOfAWriterRefusesTextThatIsNotUtf8, .name = "everyCallOfAWriterRefusesTextThatIsNotUtf8"},
        {.body = everyReadOfAReleasedReaderFails, .name = "everyReadOfAReleasedReaderFails"},
        {.body = everyLookupOfAReaderRefusesTextThatIsNotUtf8, .name = "everyLookupOfAReaderRefusesTextThatIsNotUtf8"},
        {
            .body = aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas,
            .name = "aChangeWaitingBehindAReaderIsCancelledAndLeavesTheGroupAsItWas",
        },
        {.body = aValueThatIsNoEnumeratorEndsTheProgram, .name = "aValueThatIsNoEnumeratorEndsTheProgram"},
    };
    constexpr size_t COUNT = sizeof tests / sizeof tests[0];
    size_t failed = 0U;

    for (size_t index = 0U; COUNT > index; ++index) {
        Check check = {.test = tests[index].name, .failures = 0U};
        tests[index].body(&check);
        failed += 0U == check.failures ? 0U : 1U;
    }

    (void)printf("%zu of %zu tests passed\n", COUNT - failed, COUNT);

    return 0U == failed ? EXIT_SUCCESS : EXIT_FAILURE;
}
